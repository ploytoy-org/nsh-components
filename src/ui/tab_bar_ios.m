#import <UIKit/UIKit.h>
#import <CoreGraphics/CoreGraphics.h>
#import <objc/message.h>
#import <math.h>

static void NSHCSetTabSelectedImage(UITab *tab, UIImage * _Nullable image) API_AVAILABLE(ios(18.0)) {
    SEL sel = NSSelectorFromString(@"setSelectedImage:");
    if ([tab respondsToSelector:sel]) {
        ((void (*)(id, SEL, UIImage * _Nullable))objc_msgSend)(tab, sel, image);
    }
}

typedef void (*NSHCTabBarEmit)(void *ctx, const uint8_t *data, size_t len);
typedef uint8_t *(*NSHCTabSvgRasterize)(const uint8_t *svg, size_t len, uint32_t max_px, uint32_t *out_w, uint32_t *out_h, size_t *out_len);
typedef void (*NSHCTabFreeRgba)(uint8_t *ptr, size_t len);

static NSCache<NSString *, UIImage *> *NSHCTabIconCache(void) {
    static NSCache<NSString *, UIImage *> *cache = nil;
    static dispatch_once_t onceToken;
    dispatch_once(&onceToken, ^{
        cache = [[NSCache alloc] init];
        cache.countLimit = 128;
    });
    return cache;
}

static UIColor *NSHCColorFromRgb(uint32_t rgb) {
    return [UIColor colorWithRed:((rgb >> 16) & 255) / 255.0
                           green:((rgb >> 8) & 255) / 255.0
                            blue:(rgb & 255) / 255.0
                           alpha:1.0];
}

static UIImage *NSHCRasterizeSvgImage(NSString *svg,
                                      CGFloat ptSize,
                                      CGFloat scale,
                                      NSHCTabSvgRasterize rasterize,
                                      NSHCTabFreeRgba freeRgba) {
    if (!svg.length || !rasterize || !freeRgba) return nil;
    CGFloat safeScale = scale >= 1.0 ? scale : 3.0;
    NSString *key = [NSString stringWithFormat:@"%.1f@%.1f:%@", ptSize, safeScale, svg];
    UIImage *cached = [NSHCTabIconCache() objectForKey:key];
    if (cached) return cached;

    NSData *utf8 = [svg dataUsingEncoding:NSUTF8StringEncoding];
    if (!utf8.length) return nil;
    uint32_t maxPx = (uint32_t)MAX(16, llround(ptSize * safeScale));
    uint32_t w = 0, h = 0;
    size_t byteLen = 0;
    uint8_t *pixels = rasterize(utf8.bytes, utf8.length, maxPx, &w, &h, &byteLen);
    if (!pixels || w == 0 || h == 0 || byteLen < (size_t)w * (size_t)h * 4) {
        if (pixels) freeRgba(pixels, byteLen);
        return nil;
    }

    NSData *copy = [NSData dataWithBytes:pixels length:byteLen];
    freeRgba(pixels, byteLen);

    CGColorSpaceRef space = CGColorSpaceCreateDeviceRGB();
    CGDataProviderRef provider = CGDataProviderCreateWithCFData((__bridge CFDataRef)copy);
    CGImageRef cgImage = CGImageCreate(
        w,
        h,
        8,
        32,
        (size_t)w * 4,
        space,
        (CGBitmapInfo)(kCGBitmapByteOrderDefault | kCGImageAlphaPremultipliedLast),
        provider,
        NULL,
        true,
        kCGRenderingIntentDefault
    );
    CGDataProviderRelease(provider);
    CGColorSpaceRelease(space);
    if (!cgImage) return nil;

    UIImage *img = [[UIImage imageWithCGImage:cgImage scale:safeScale orientation:UIImageOrientationUp]
        imageWithRenderingMode:UIImageRenderingModeAlwaysTemplate];
    CGImageRelease(cgImage);
    if (img) [NSHCTabIconCache() setObject:img forKey:key];
    return img;
}

static UIImage *NSHCTabIconImage(NSDictionary *icon,
                                 CGFloat ptSize,
                                 UIImageSymbolWeight weight,
                                 CGFloat scale,
                                 NSHCTabSvgRasterize rasterize,
                                 NSHCTabFreeRgba freeRgba) {
    if (![icon isKindOfClass:NSDictionary.class]) return nil;
    NSString *svg = [icon[@"svg"] isKindOfClass:NSString.class] ? icon[@"svg"] : nil;
    if (svg.length) {
        UIImage *svgImg = NSHCRasterizeSvgImage(svg, ptSize, scale, rasterize, freeRgba);
        if (svgImg) return svgImg;
    }
    NSString *symbol = [icon[@"symbol"] isKindOfClass:NSString.class] ? icon[@"symbol"] : nil;
    if (symbol.length) {
        UIImageSymbolConfiguration *cfg = [UIImageSymbolConfiguration configurationWithPointSize:ptSize weight:weight];
        UIImage *symImg = [UIImage systemImageNamed:symbol withConfiguration:cfg];
        return symImg ?: [UIImage systemImageNamed:symbol];
    }
    return nil;
}

// 透明穿透占位视图：无托管子视图时不拦截触摸；托管导航栈时将触摸透传给子视图。
@interface NSHCTabPassthroughView : UIView
@end
@implementation NSHCTabPassthroughView
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    for (UIView *sub in self.subviews) {
        if (sub.hidden || sub.alpha < 0.01 || !sub.userInteractionEnabled) continue;
        CGPoint p = [sub convertPoint:point fromView:self];
        if ([sub pointInside:p withEvent:event]) return YES;
    }
    return NO;
}
@end

// 占位页面控制器：
// - 独立滚动页模式（如 Gallery TabBar 示例）：作为透明穿透视图，绑定同级 UIScrollView；
// - 导航栈托管模式（如多 Tab 各自拥有 nav_stack()）：将当前活跃的 UINavigationController
//   收编为子控制器，使 nav.tabBarController 指向 UITabBarController，同时完整保留大标题、
//   顶栏滚动模糊与 iOS 26 原生底栏滚动收起（UITabBarMinimizeBehaviorOnScrollDown）。
@interface NSHCTabPlaceholderVC : UIViewController
@property(nonatomic,weak) UIScrollView *trackedScrollView;
@property(nonatomic,weak) UINavigationController *hostedNav;
@end
@implementation NSHCTabPlaceholderVC
- (void)loadView {
    NSHCTabPassthroughView *v = [[NSHCTabPassthroughView alloc] initWithFrame:CGRectZero];
    v.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    v.backgroundColor = UIColor.clearColor;
    v.opaque = NO;
    self.view = v;
}
- (UIViewController *)childViewControllerForStatusBarHidden {
    return self.hostedNav ?: [super childViewControllerForStatusBarHidden];
}
- (UIViewController *)childViewControllerForStatusBarStyle {
    return self.hostedNav ?: [super childViewControllerForStatusBarStyle];
}
- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    if (self.hostedNav && self.hostedNav.view.superview == self.view) {
        if (!CGRectEqualToRect(self.hostedNav.view.frame, self.view.bounds)) {
            self.hostedNav.view.frame = self.view.bounds;
        }
    }
}
- (void)adoptNavigationController:(UINavigationController *)nav {
    if (self.hostedNav == nav && nav.parentViewController == self && nav.view.superview == self.view) return;
    [self releaseNavigationControllerToOwner:nil originalSuperview:nil];
    if (!nav) return;
    [self loadViewIfNeeded];
    if (nav.parentViewController && nav.parentViewController != self) {
        [nav willMoveToParentViewController:nil];
        [nav.view removeFromSuperview];
        [nav removeFromParentViewController];
    }
    if (nav.parentViewController != self) {
        [self addChildViewController:nav];
    }
    nav.view.frame = self.view.bounds;
    nav.view.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    if (nav.view.superview != self.view) {
        [self.view addSubview:nav.view];
    }
    [nav didMoveToParentViewController:self];
    self.hostedNav = nav;
}
- (void)releaseNavigationControllerToOwner:(UIViewController *)fallbackOwner
                         originalSuperview:(UIView *)origSuperview {
    UINavigationController *nav = self.hostedNav;
    self.hostedNav = nil;
    if (!nav || nav.parentViewController != self) return;
    [nav willMoveToParentViewController:nil];
    [nav.view removeFromSuperview];
    [nav removeFromParentViewController];
    if (!fallbackOwner) return;
    UIView *targetSuperview = (origSuperview && origSuperview.window) ? origSuperview : fallbackOwner.view;
    if (targetSuperview && targetSuperview.window) {
        [fallbackOwner addChildViewController:nav];
        nav.view.frame = targetSuperview.bounds;
        nav.view.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
        if (targetSuperview == fallbackOwner.view) {
            [targetSuperview insertSubview:nav.view atIndex:0];
        } else {
            [targetSuperview addSubview:nav.view];
        }
        [nav didMoveToParentViewController:fallbackOwner];
    }
}
- (void)bindScrollView:(UIScrollView *)scrollView {
    if (self.trackedScrollView == scrollView) return;
    self.trackedScrollView = scrollView;
    if (@available(iOS 15.0, *)) {
        [self setContentScrollView:scrollView forEdge:NSDirectionalRectEdgeBottom];
    }
}
@end

// iOS 26+ 原生底部附属条视图（UITabAccessory）：
// - Regular（展开态）：左侧圆角图标槽 + 主/副标题 + 最多 2 个操作按钮；
// - Inline（收起态嵌入左右圆球之间）：紧凑图标 + 单行主标题 + 主操作按钮。
API_AVAILABLE(ios(26.0))
@interface NSHCTabAccessoryView : UIView <UIGestureRecognizerDelegate>
@property(nonatomic,strong) UIView *iconBadge;
@property(nonatomic,strong) UIImageView *iconView;
@property(nonatomic,strong) UIStackView *textStack;
@property(nonatomic,strong) UILabel *titleLabel;
@property(nonatomic,strong) UILabel *subtitleLabel;
@property(nonatomic,strong) UIStackView *actionsStack;
@property(nonatomic,strong) NSLayoutConstraint *badgeWidth;
@property(nonatomic,strong) NSLayoutConstraint *badgeHeight;
@property(nonatomic,strong) NSLayoutConstraint *leadingMargin;
@property(nonatomic,strong) NSLayoutConstraint *trailingMargin;
@property(nonatomic,strong) NSArray<NSDictionary *> *actionModels;
@property(nonatomic,strong) UIColor *accentColor;
@property(nonatomic,strong) UIColor *iconTintColor;
@property(nonatomic,assign) BOOL hasIcon;
@property(nonatomic,assign) BOOL hasSubtitle;
@property(nonatomic,assign) BOOL isInline;
@property(nonatomic,copy) void (^onPressBody)(void);
@property(nonatomic,copy) void (^onPressAction)(NSString *actionId);
@end

API_AVAILABLE(ios(26.0))
@implementation NSHCTabAccessoryView
- (instancetype)initWithFrame:(CGRect)frame {
    if (!(self = [super initWithFrame:frame])) return nil;
    self.backgroundColor = UIColor.clearColor;
    self.isAccessibilityElement = NO;

    _iconBadge = [UIView new];
    _iconBadge.translatesAutoresizingMaskIntoConstraints = NO;
    _iconBadge.layer.cornerRadius = 8.0;
    _iconBadge.clipsToBounds = YES;

    _iconView = [UIImageView new];
    _iconView.contentMode = UIViewContentModeScaleAspectFit;
    _iconView.translatesAutoresizingMaskIntoConstraints = NO;
    [_iconBadge addSubview:_iconView];

    _titleLabel = [UILabel new];
    _titleLabel.font = [UIFont systemFontOfSize:14 weight:UIFontWeightSemibold];
    _titleLabel.textColor = UIColor.labelColor;
    _titleLabel.lineBreakMode = NSLineBreakByTruncatingTail;
    _titleLabel.numberOfLines = 1;
    [_titleLabel setContentHuggingPriority:UILayoutPriorityDefaultLow forAxis:UILayoutConstraintAxisHorizontal];

    _subtitleLabel = [UILabel new];
    _subtitleLabel.font = [UIFont systemFontOfSize:11.5 weight:UIFontWeightRegular];
    _subtitleLabel.textColor = UIColor.secondaryLabelColor;
    _subtitleLabel.lineBreakMode = NSLineBreakByTruncatingTail;
    _subtitleLabel.numberOfLines = 1;
    _subtitleLabel.hidden = YES;
    [_subtitleLabel setContentHuggingPriority:UILayoutPriorityDefaultLow forAxis:UILayoutConstraintAxisHorizontal];

    _textStack = [[UIStackView alloc] initWithArrangedSubviews:@[_titleLabel, _subtitleLabel]];
    _textStack.axis = UILayoutConstraintAxisVertical;
    _textStack.alignment = UIStackViewAlignmentFill;
    _textStack.spacing = 1.0;
    _textStack.translatesAutoresizingMaskIntoConstraints = NO;
    [_textStack setContentHuggingPriority:UILayoutPriorityDefaultLow forAxis:UILayoutConstraintAxisHorizontal];
    [_textStack setContentCompressionResistancePriority:UILayoutPriorityDefaultLow forAxis:UILayoutConstraintAxisHorizontal];

    _actionsStack = [UIStackView new];
    _actionsStack.axis = UILayoutConstraintAxisHorizontal;
    _actionsStack.alignment = UIStackViewAlignmentCenter;
    _actionsStack.spacing = 4.0;
    _actionsStack.translatesAutoresizingMaskIntoConstraints = NO;
    [_actionsStack setContentCompressionResistancePriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];
    [_actionsStack setContentHuggingPriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];

    UIStackView *row = [[UIStackView alloc] initWithArrangedSubviews:@[_iconBadge, _textStack, _actionsStack]];
    row.axis = UILayoutConstraintAxisHorizontal;
    row.alignment = UIStackViewAlignmentCenter;
    row.spacing = 10.0;
    row.translatesAutoresizingMaskIntoConstraints = NO;
    [self addSubview:row];

    _badgeWidth = [_iconBadge.widthAnchor constraintEqualToConstant:30.0];
    _badgeHeight = [_iconBadge.heightAnchor constraintEqualToConstant:30.0];
    _leadingMargin = [row.leadingAnchor constraintEqualToAnchor:self.leadingAnchor constant:14.0];
    _trailingMargin = [row.trailingAnchor constraintEqualToAnchor:self.trailingAnchor constant:-12.0];

    [NSLayoutConstraint activateConstraints:@[
        _leadingMargin,
        _trailingMargin,
        [row.centerYAnchor constraintEqualToAnchor:self.centerYAnchor],
        [row.topAnchor constraintGreaterThanOrEqualToAnchor:self.topAnchor constant:4.0],
        [row.bottomAnchor constraintLessThanOrEqualToAnchor:self.bottomAnchor constant:-4.0],
        _badgeWidth,
        _badgeHeight,
        [_iconView.centerXAnchor constraintEqualToAnchor:_iconBadge.centerXAnchor],
        [_iconView.centerYAnchor constraintEqualToAnchor:_iconBadge.centerYAnchor],
        [_iconView.widthAnchor constraintLessThanOrEqualToAnchor:_iconBadge.widthAnchor constant:-6.0],
        [_iconView.heightAnchor constraintLessThanOrEqualToAnchor:_iconBadge.heightAnchor constant:-6.0],
    ]];

    UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(handleBodyTap)];
    tap.delegate = self;
    [self addGestureRecognizer:tap];

    __weak typeof(self) weak = self;
    [self registerForTraitChanges:@[UITraitTabAccessoryEnvironment.class] withHandler:^(__kindof id<UITraitEnvironment> env, __unused UITraitCollection *prev) {
        UITabAccessoryEnvironment mode = (UITabAccessoryEnvironment)[env.traitCollection valueForNSIntegerTrait:UITraitTabAccessoryEnvironment.class];
        weak.isInline = (mode == UITabAccessoryEnvironmentInline);
        [weak applyEnvironmentLayout];
    }];
    return self;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gestureRecognizer shouldReceiveTouch:(UITouch *)touch {
    for (UIView *v = touch.view; v && v != self; v = v.superview) {
        if ([v isKindOfClass:UIControl.class]) return NO;
    }
    return YES;
}

- (void)handleBodyTap {
    if (self.onPressBody) self.onPressBody();
}

- (void)applyEnvironmentLayout {
    BOOL compact = self.isInline;
    self.leadingMargin.constant = compact ? 12.0 : 14.0;
    self.trailingMargin.constant = compact ? -8.0 : -12.0;
    self.badgeWidth.constant = compact ? 22.0 : 30.0;
    self.badgeHeight.constant = compact ? 22.0 : 30.0;
    self.iconBadge.hidden = !self.hasIcon;
    UIColor *iconColor = self.iconTintColor ?: self.accentColor ?: UIColor.systemBlueColor;
    self.iconView.tintColor = iconColor;
    self.iconBadge.backgroundColor = compact ? UIColor.clearColor : [iconColor colorWithAlphaComponent:0.14];
    self.subtitleLabel.hidden = compact || !self.hasSubtitle;
    self.titleLabel.font = [UIFont systemFontOfSize:(compact ? 13.5 : 14.0) weight:UIFontWeightSemibold];

    // 收起态空间紧凑，仅展示主动作按钮；展开态最多展示 2 个按钮。
    NSUInteger index = 0;
    for (UIView *sub in self.actionsStack.arrangedSubviews) {
        sub.hidden = compact && index > 0;
        index++;
    }
}

- (void)updateWithModel:(NSDictionary *)acc
                   tint:(UIColor *)tint
                  scale:(CGFloat)scale
              rasterize:(NSHCTabSvgRasterize)rasterize
               freeRgba:(NSHCTabFreeRgba)freeRgba {
    self.accentColor = tint;
    self.tintColor = tint;

    NSString *title = [acc[@"title"] isKindOfClass:NSString.class] ? acc[@"title"] : @"";
    NSString *subtitle = [acc[@"subtitle"] isKindOfClass:NSString.class] ? acc[@"subtitle"] : nil;
    self.titleLabel.text = title;
    self.subtitleLabel.text = subtitle;
    self.hasSubtitle = subtitle.length > 0;

    if ([acc[@"iconTint"] isKindOfClass:NSNumber.class]) {
        self.iconTintColor = NSHCColorFromRgb([acc[@"iconTint"] unsignedIntValue]);
    } else {
        self.iconTintColor = nil;
    }

    UIImage *leadImg = NSHCTabIconImage(acc[@"icon"], 16.0, UIImageSymbolWeightSemibold, scale, rasterize, freeRgba);
    self.iconView.image = leadImg;
    self.hasIcon = (leadImg != nil);

    NSArray<NSDictionary *> *actions = [acc[@"actions"] isKindOfClass:NSArray.class] ? acc[@"actions"] : @[];
    NSUInteger count = MIN(actions.count, 2);
    NSArray<NSDictionary *> *sliced = [actions subarrayWithRange:NSMakeRange(0, count)];
    self.actionModels = sliced;

    for (UIView *old in [self.actionsStack.arrangedSubviews copy]) {
        [self.actionsStack removeArrangedSubview:old];
        [old removeFromSuperview];
    }

    __weak typeof(self) weak = self;
    for (NSUInteger i = 0; i < count; i++) {
        NSDictionary *act = sliced[i];
        NSString *actId = [act[@"id"] isKindOfClass:NSString.class] ? act[@"id"] : @"";
        NSString *label = [act[@"label"] isKindOfClass:NSString.class] ? act[@"label"] : @"";
        BOOL disabled = [act[@"disabled"] boolValue];
        UIImage *actImg = NSHCTabIconImage(act[@"icon"], 16.0, UIImageSymbolWeightSemibold, scale, rasterize, freeRgba);

        UIButton *btn = [UIButton buttonWithType:UIButtonTypeSystem];
        btn.translatesAutoresizingMaskIntoConstraints = NO;
        btn.tintColor = tint;
        btn.enabled = !disabled;
        btn.accessibilityLabel = label.length ? label : actId;
        if (actImg) {
            [btn setImage:actImg forState:UIControlStateNormal];
        } else {
            [btn setTitle:label forState:UIControlStateNormal];
            btn.titleLabel.font = [UIFont systemFontOfSize:13 weight:UIFontWeightSemibold];
        }
        [btn addAction:[UIAction actionWithHandler:^(__unused UIAction *a) {
            if (weak.onPressAction && actId.length) weak.onPressAction(actId);
        }] forControlEvents:UIControlEventTouchUpInside];
        [btn setContentHuggingPriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];
        [btn setContentCompressionResistancePriority:UILayoutPriorityRequired forAxis:UILayoutConstraintAxisHorizontal];
        [NSLayoutConstraint activateConstraints:@[
            actImg
                ? [btn.widthAnchor constraintEqualToConstant:34.0]
                : [btn.widthAnchor constraintGreaterThanOrEqualToConstant:34.0],
            [btn.heightAnchor constraintEqualToConstant:34.0],
        ]];
        [self.actionsStack addArrangedSubview:btn];
    }
    self.actionsStack.hidden = (count == 0);

    UITabAccessoryEnvironment currentEnv = (UITabAccessoryEnvironment)[self.traitCollection valueForNSIntegerTrait:UITraitTabAccessoryEnvironment.class];
    self.isInline = (currentEnv == UITabAccessoryEnvironmentInline);
    [self applyEnvironmentLayout];
}
@end

// 不可见代理 UITabBar：接收 NSH navigation.rs 发出的 nshSetBottomHidden: 并转发给 UITabBarController。
@interface NSHCTabBarVisibilityProxy : UITabBar
@property(nonatomic,copy) void (^onHiddenChange)(BOOL hidden);
@end
@implementation NSHCTabBarVisibilityProxy
- (void)nshSetBottomHidden:(BOOL)hidden {
    if (self.onHiddenChange) self.onHiddenChange(hidden);
}
@end

@interface NSHCTabBarHost : UIView <UITabBarControllerDelegate>
@property(nonatomic,strong) UITabBarController *tabController;
@property(nonatomic,strong) NSMutableArray<NSHCTabPlaceholderVC *> *placeholders;
@property(nonatomic,strong) NSMapTable<UINavigationController *, UIView *> *originalNavSuperviews;
@property(nonatomic,strong) NSHCTabBarVisibilityProxy *visibilityProxy;
@property(nonatomic,weak) UIViewController *ownerViewController;
@property(nonatomic,copy) NSArray<NSDictionary *> *lastItems;
@property(nonatomic,assign) NSInteger lastSearchIndex;
@property(nonatomic,assign) BOOL lastSearchProminent;
@property(nonatomic,assign) BOOL lastLabelsHidden;
@property(nonatomic,assign) uint64_t tabIdSeq;
@property(nonatomic,assign) BOOL appHidden;
@property(nonatomic,assign) BOOL navHidden;
@property(nonatomic,assign) BOOL applyingFromModel;
@property(nonatomic,strong) UIColor *accentColor;
@property(nonatomic,assign) NSHCTabBarEmit emit;
@property(nonatomic,assign) NSHCTabSvgRasterize rasterize;
@property(nonatomic,assign) NSHCTabFreeRgba freeRgba;
@property(nonatomic,assign) void *context;
@end

@implementation NSHCTabBarHost

- (instancetype)initWithFrame:(CGRect)frame {
    if (!(self = [super initWithFrame:frame])) return nil;
    self.backgroundColor = UIColor.clearColor;
    self.opaque = NO;
    self.clipsToBounds = NO;
    _placeholders = [NSMutableArray array];
    _originalNavSuperviews = [NSMapTable weakToWeakObjectsMapTable];
    _lastSearchIndex = -1;

    _tabController = [[UITabBarController alloc] init];
    _tabController.delegate = self;
    _tabController.view.backgroundColor = UIColor.clearColor;
    _tabController.view.opaque = NO;
    if (@available(iOS 17.0, *)) {
        // 无论 iPhone、iPad 窄窗还是 iPad 宽屏，均强制底栏控制器使用 Compact 底部悬浮胶囊形态
        // （竖排图标+文字、滚动自动收起为左右双圆球、UITabAccessory 嵌入双圆球之间），
        // 仅作用于本控制器壳，不影响宿主页面的 Regular 布局特征。
        _tabController.traitOverrides.horizontalSizeClass = UIUserInterfaceSizeClassCompact;
    }
    if (@available(iOS 18.0, *)) {
        _tabController.mode = UITabBarControllerModeTabBar;
    }

    // 轻量代理用于响应 NSH navigation.rs 的 hidesBottomBarWhenPushed 协议。
    _visibilityProxy = [[NSHCTabBarVisibilityProxy alloc] initWithFrame:CGRectZero];
    _visibilityProxy.alpha = 0.0;
    _visibilityProxy.userInteractionEnabled = NO;
    __weak typeof(self) weak = self;
    _visibilityProxy.onHiddenChange = ^(BOOL hidden) {
        weak.navHidden = hidden;
        [weak applyVisibilityAnimated:YES];
    };
    [self addSubview:_visibilityProxy];
    [NSNotificationCenter.defaultCenter addObserver:self
                                           selector:@selector(scheduleScrollViewResync)
                                               name:@"NSHCScrollViewDidAppearNotification"
                                             object:nil];
    return self;
}

- (void)dealloc {
    [NSNotificationCenter.defaultCenter removeObserver:self];
}

- (UIViewController *)hostViewController {
    UIResponder *r = self.nextResponder;
    while (r && ![r isKindOfClass:UIViewController.class]) {
        r = r.nextResponder;
    }
    return (UIViewController *)r;
}

- (CGFloat)displayScale {
    CGFloat s = self.traitCollection.displayScale;
    if (s < 1.0 && self.window.windowScene.screen) {
        s = self.window.windowScene.screen.scale;
    }
    return s >= 1.0 ? s : 3.0;
}

- (void)attachIfNeeded {
    UIViewController *owner = [self hostViewController];
    if (!owner) return;
    self.ownerViewController = owner;
    if (self.tabController.parentViewController != owner) {
        if (self.tabController.parentViewController) {
            [self.tabController willMoveToParentViewController:nil];
            [self.tabController.view removeFromSuperview];
            [self.tabController removeFromParentViewController];
        }
        [owner addChildViewController:self.tabController];
        [self addSubview:self.tabController.view];
        [self.tabController didMoveToParentViewController:owner];
    }
    [self syncControllerFrameWithOwner:owner];
    [self syncContentScrollView];
}

- (void)syncControllerFrameWithOwner:(UIViewController *)owner {
    if (!owner || !self.window) return;
    // 将 tabController.view 对齐到所属页面视图的完整范围，使 UITabBarController
    // 的安全区、底部胶囊位置与滚动重叠计算与全屏控制器一致；
    // 外层 NSHCTabBarHost 通过 pointInside/hitTest 仅拦截 tabBar 与 bottomAccessory 触摸。
    CGRect ownerBounds = [self convertRect:owner.view.bounds fromView:owner.view];
    if (!CGRectIsEmpty(ownerBounds) && !CGRectEqualToRect(self.tabController.view.frame, ownerBounds)) {
        self.tabController.view.frame = ownerBounds;
        [self.tabController.view setNeedsLayout];
    }
}

// 查找同级根控制器下的全屏 UINavigationController（多 Tab 各自挂载 nav_stack() 场景）。
- (UINavigationController *)findPrimarySiblingNavigationController {
    UIViewController *owner = [self hostViewController];
    if (!owner || !owner.view) return nil;
    // 优先检查 owner 下新挂载的导航栈（例如切换 Tab 后 NSH 新建的 nav_stack()）。
    for (UIViewController *child in owner.childViewControllers) {
        if (child == self.tabController) continue;
        if ([child isKindOfClass:UINavigationController.class]) {
            UINavigationController *nav = (UINavigationController *)child;
            if (nav.isViewLoaded && !nav.view.hidden && nav.view.alpha > 0.01
                && nav.viewControllers.count > 0) {
                return nav;
            }
        }
    }
    for (NSHCTabPlaceholderVC *vc in self.placeholders) {
        UINavigationController *hosted = vc.hostedNav;
        if (hosted && hosted.parentViewController == vc && hosted.viewControllers.count > 0) {
            return hosted;
        }
    }
    return nil;
}

// 查找同级 NSH 页面或已托管导航栈中当前可见且最主要的垂直可滚动视图（兼容 NshScrollView 与 NativeList UICollectionView）。
- (UIScrollView *)findPrimarySiblingScrollView {
    UIViewController *owner = [self hostViewController];
    if (!owner || !owner.view) return nil;
    UIView *root = owner.view;
    CGRect visibleRect = root.bounds;
    NSMutableArray<UIView *> *queue = [NSMutableArray arrayWithObject:root];
    UIScrollView *best = nil;
    CGFloat bestScore = -1.0;
    while (queue.count > 0) {
        UIView *v = queue.firstObject;
        [queue removeObjectAtIndex:0];
        if (v.hidden || v.alpha < 0.01) continue;
        if (v == self) {
            // 若已将活跃导航栈收编进占位页，也要搜索其内部当前可见列表。
            for (NSHCTabPlaceholderVC *vc in self.placeholders) {
                if (vc.hostedNav.isViewLoaded) [queue addObject:vc.hostedNav.view];
            }
            continue;
        }
        if ([v isKindOfClass:UITabBar.class] || [v isKindOfClass:UINavigationBar.class]) continue;
        if ([v isKindOfClass:UIScrollView.class]) {
            UIScrollView *sv = (UIScrollView *)v;
            if (sv.scrollEnabled && sv.bounds.size.width > 120.0 && sv.bounds.size.height > 120.0) {
                CGRect frameInRoot = [sv convertRect:sv.bounds toView:root];
                if (CGRectIntersectsRect(frameInRoot, visibleRect)) {
                    CGFloat overflow = MAX(0.0, sv.contentSize.height - sv.bounds.size.height);
                    BOOL isCollection = [sv isKindOfClass:UICollectionView.class] || [sv isKindOfClass:UITableView.class];
                    CGFloat midX = CGRectGetMidX(frameInRoot);
                    BOOL centeredOnScreen = midX >= 0.0 && midX <= visibleRect.size.width;
                    CGFloat score = sv.bounds.size.height
                        + (centeredOnScreen ? 50000.0 : 0.0)
                        + (overflow > 1.0 ? 10000.0 : 0.0)
                        + (sv.alwaysBounceVertical || isCollection ? 500.0 : 0.0);
                    if (score > bestScore) {
                        bestScore = score;
                        best = sv;
                    }
                }
            }
        }
        for (UIView *sub in v.subviews) {
            if (sub != self) [queue addObject:sub];
        }
    }
    return best;
}

- (void)rememberOriginalSuperviewForNav:(UINavigationController *)nav {
    if (!nav || !nav.isViewLoaded) return;
    UIView *sv = nav.view.superview;
    if (sv && ![sv isKindOfClass:NSHCTabPassthroughView.class]) {
        [self.originalNavSuperviews setObject:sv forKey:nav];
    }
}

- (void)syncContentScrollView {
    if (self.applyingFromModel) return;
    UINavigationController *siblingNav = [self findPrimarySiblingNavigationController];
    UIViewController *selected = self.tabController.selectedViewController;
    if (siblingNav && [selected isKindOfClass:NSHCTabPlaceholderVC.class]) {
        [self rememberOriginalSuperviewForNav:siblingNav];
        NSHCTabPlaceholderVC *selectedVC = (NSHCTabPlaceholderVC *)selected;
        for (NSHCTabPlaceholderVC *vc in self.placeholders) {
            if (vc != selectedVC && vc.hostedNav != nil) {
                if (vc.hostedNav == siblingNav) {
                    // 同一导航栈在占位控制器间切换时仅解绑父子关系，原始 superview 由 host 持久保存。
                    [vc releaseNavigationControllerToOwner:nil originalSuperview:nil];
                } else {
                    UIViewController *owner = [self hostViewController] ?: self.ownerViewController;
                    UIView *orig = [self.originalNavSuperviews objectForKey:vc.hostedNav];
                    [vc releaseNavigationControllerToOwner:owner originalSuperview:orig];
                }
            }
        }
        [selectedVC adoptNavigationController:siblingNav];
    }
    UIScrollView *sv = [self findPrimarySiblingScrollView];
    for (NSHCTabPlaceholderVC *vc in self.placeholders) {
        UIScrollView *target = (vc == selected) ? sv : nil;
        if (vc.trackedScrollView != target) {
            [vc bindScrollView:target];
        }
    }
}

- (void)scheduleScrollViewResync {
    __weak typeof(self) weak = self;
    dispatch_async(dispatch_get_main_queue(), ^{
        [weak syncContentScrollView];
    });
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 60 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        [weak syncContentScrollView];
    });
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 380 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        [weak syncContentScrollView];
    });
}

- (void)didMoveToWindow {
    [super didMoveToWindow];
    if (self.window) {
        [self attachIfNeeded];
        [self scheduleScrollViewResync];
    }
}

- (void)layoutSubviews {
    [super layoutSubviews];
    [self attachIfNeeded];
}

- (BOOL)hasHostedNavigation {
    for (NSHCTabPlaceholderVC *vc in self.placeholders) {
        if (vc.hostedNav && vc.hostedNav.view.superview == vc.view) return YES;
    }
    return NO;
}

// 拦截落在系统 tabBar、bottomAccessory 或已托管导航栈上的触摸；独立叠层模式其余区域全部透传。
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    if (self.hidden) return NO;
    if ([self hasHostedNavigation]) {
        CGPoint p = [self.tabController.view convertPoint:point fromView:self];
        if ([self.tabController.view pointInside:p withEvent:event]) {
            return YES;
        }
    }
    if (self.appHidden || self.navHidden) return NO;
    UITabBar *bar = self.tabController.tabBar;
    if (bar && !bar.hidden && bar.alpha > 0.01) {
        CGPoint p = [bar convertPoint:point fromView:self];
        if ([bar hitTest:p withEvent:event] != nil) {
            return YES;
        }
    }
    if (@available(iOS 26.0, *)) {
        UIView *acc = self.tabController.bottomAccessory.contentView;
        UIView *accHost = acc.superview ?: acc;
        if (accHost && !accHost.hidden && accHost.alpha > 0.01) {
            CGPoint p = [accHost convertPoint:point fromView:self];
            if ([accHost pointInside:p withEvent:event]) {
                return YES;
            }
        }
    }
    return NO;
}

- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    if (![self pointInside:point withEvent:event]) return nil;
    CGPoint p = [self.tabController.view convertPoint:point fromView:self];
    UIView *target = [self.tabController.view hitTest:p withEvent:event];
    if (target == self.tabController.view) return nil;
    return target;
}

- (void)applyVisibilityAnimated:(BOOL)animated {
    BOOL shouldHide = self.appHidden || self.navHidden;
    if (@available(iOS 18.0, *)) {
        if (self.tabController.isTabBarHidden != shouldHide) {
            [self.tabController setTabBarHidden:shouldHide animated:animated];
        }
    } else {
        self.tabController.tabBar.hidden = shouldHide;
    }
}

- (void)emitEvent:(NSDictionary *)payload {
    if (!self.emit) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:payload options:0 error:nil];
    if (data) self.emit(self.context, data.bytes, data.length);
}

- (void)updateWithJSON:(NSString *)json {
    if (!json.length) return;
    NSDictionary *model = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    if (![model isKindOfClass:NSDictionary.class]) return;

    self.overrideUserInterfaceStyle = [model[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    unsigned rgba = [model[@"color"] unsignedIntValue];
    UIColor *tint = [UIColor colorWithRed:((rgba >> 24) & 255) / 255.0
                                    green:((rgba >> 16) & 255) / 255.0
                                     blue:((rgba >> 8) & 255) / 255.0
                                    alpha:(rgba & 255) / 255.0];
    self.accentColor = tint;
    self.tabController.view.tintColor = tint;
    self.tabController.tabBar.tintColor = tint;

    BOOL wasHidden = self.appHidden;
    self.appHidden = [model[@"hidden"] boolValue];
    [self applyVisibilityAnimated:NO];
    if (wasHidden && !self.appHidden) {
        [self scheduleScrollViewResync];
    }

    CGFloat scale = [self displayScale];

    if (@available(iOS 26.0, *)) {
        BOOL minimize = [model[@"minimizeOnScroll"] boolValue];
        UITabBarMinimizeBehavior behavior = minimize
            ? UITabBarMinimizeBehaviorOnScrollDown
            : UITabBarMinimizeBehaviorNever;
        if (self.tabController.tabBarMinimizeBehavior != behavior) {
            self.tabController.tabBarMinimizeBehavior = behavior;
        }

        // 原生底部附属条（UITabAccessory）：原地更新内容，避免切状态时整条闪动重建。
        NSDictionary *acc = [model[@"accessory"] isKindOfClass:NSDictionary.class] ? model[@"accessory"] : nil;
        if (acc) {
            NSHCTabAccessoryView *accView = nil;
            if ([self.tabController.bottomAccessory.contentView isKindOfClass:NSHCTabAccessoryView.class]) {
                accView = (NSHCTabAccessoryView *)self.tabController.bottomAccessory.contentView;
            } else {
                accView = [[NSHCTabAccessoryView alloc] initWithFrame:CGRectMake(0, 0, 320, 48)];
                __weak typeof(self) weak = self;
                accView.onPressBody = ^{
                    [weak emitEvent:@{@"kind": @"accessoryPress"}];
                };
                accView.onPressAction = ^(NSString *actionId) {
                    [weak emitEvent:@{@"kind": @"accessoryAction", @"id": actionId}];
                };
                UITabAccessory *accessory = [[UITabAccessory alloc] initWithContentView:accView];
                [self.tabController setBottomAccessory:accessory animated:self.window != nil];
            }
            [accView updateWithModel:acc tint:tint scale:scale rasterize:self.rasterize freeRgba:self.freeRgba];
        } else if (self.tabController.bottomAccessory != nil) {
            [self.tabController setBottomAccessory:nil animated:self.window != nil];
        }
    }

    NSArray<NSDictionary *> *items = [model[@"items"] isKindOfClass:NSArray.class] ? model[@"items"] : @[];
    NSInteger searchIndex = [model[@"searchTabIndex"] isKindOfClass:NSNumber.class] ? [model[@"searchTabIndex"] integerValue] : -1;
    BOOL searchProminent = [model[@"searchProminent"] boolValue];
    BOOL labelsHidden = [model[@"labelsHidden"] boolValue];
    NSInteger selectedIndex = [model[@"selectedIndex"] isKindOfClass:NSNumber.class] ? [model[@"selectedIndex"] integerValue] : 0;

    BOOL rebuild = !(self.lastItems && [self.lastItems isEqualToArray:items])
        || self.lastSearchIndex != searchIndex
        || self.lastSearchProminent != searchProminent
        || self.lastLabelsHidden != labelsHidden;

    if (rebuild) {
        UIViewController *owner = [self hostViewController] ?: self.ownerViewController;
        // 若当前已托管活跃导航栈（尤其是栈内已推入二级子页），重建底栏项时原地保留该
        // 占位控制器与活跃 UITab 实例，避免对 UINavigationController 执行父子重挂导致
        // 交互式右滑返回失去 didShowViewController / on_dismiss 回调。
        NSHCTabPlaceholderVC *preservedVC = nil;
        UIViewController *currentSelected = self.tabController.selectedViewController;
        if ([currentSelected isKindOfClass:NSHCTabPlaceholderVC.class]
            && ((NSHCTabPlaceholderVC *)currentSelected).hostedNav != nil) {
            preservedVC = (NSHCTabPlaceholderVC *)currentSelected;
        } else {
            for (NSHCTabPlaceholderVC *vc in self.placeholders) {
                if (vc.hostedNav != nil) {
                    preservedVC = vc;
                    break;
                }
            }
        }
        BOOL canPreserveSelected = (preservedVC != nil)
            && (selectedIndex >= 0 && selectedIndex < (NSInteger)items.count);
        if (!canPreserveSelected) {
            preservedVC = nil;
        }
        for (NSHCTabPlaceholderVC *vc in self.placeholders) {
            if (vc == preservedVC) continue;
            if (vc.hostedNav) {
                UIView *orig = [self.originalNavSuperviews objectForKey:vc.hostedNav];
                [vc releaseNavigationControllerToOwner:owner originalSuperview:orig];
            }
        }

        self.lastItems = items;
        self.lastSearchIndex = searchIndex;
        self.lastSearchProminent = searchProminent;
        self.lastLabelsHidden = labelsHidden;
        [self.placeholders removeAllObjects];

        if (@available(iOS 18.0, *)) {
            UITab *prevSelectedTab = (canPreserveSelected && currentSelected == preservedVC)
                ? self.tabController.selectedTab
                : nil;
            NSMutableArray<UITab *> *tabs = [NSMutableArray arrayWithCapacity:items.count];
            for (NSUInteger i = 0; i < items.count; i++) {
                NSDictionary *item = items[i];
                NSString *title = [item[@"title"] isKindOfClass:NSString.class] ? item[@"title"] : @"";
                UIImage *image = NSHCTabIconImage(item[@"icon"], 22.0, UIImageSymbolWeightRegular, scale, self.rasterize, self.freeRgba);
                UIImage *selectedImg = NSHCTabIconImage(item[@"selectedIcon"], 22.0, UIImageSymbolWeightRegular, scale, self.rasterize, self.freeRgba);
                NSString *badge = [item[@"badge"] isKindOfClass:NSString.class] ? item[@"badge"] : nil;

                BOOL reusePreserved = canPreserveSelected && ((NSInteger)i == selectedIndex);
                NSHCTabPlaceholderVC *vc = reusePreserved ? preservedVC : [[NSHCTabPlaceholderVC alloc] init];
                [self.placeholders addObject:vc];

                BOOL isSearch = ((NSInteger)i == searchIndex);
                BOOL prevIsSearch = prevSelectedTab != nil && [prevSelectedTab isKindOfClass:UISearchTab.class];
                UITab *tab = nil;
                if (reusePreserved && prevSelectedTab != nil && isSearch == prevIsSearch) {
                    // 原地复用当前选中 UITab，保持其 identifier 与已挂载的 vc/nav 树完全不被打断。
                    tab = prevSelectedTab;
                    tab.title = labelsHidden ? @"" : (title.length ? title : tab.title);
                    tab.image = image;
                    if (isSearch) {
                        if (@available(iOS 26.0, *)) {
                            ((UISearchTab *)tab).automaticallyActivatesSearch = searchProminent;
                        }
                    }
                    if (@available(iOS 26.1, *)) {
                        NSHCSetTabSelectedImage(tab, selectedImg);
                    }
                    tab.badgeValue = badge ? (badge.length ? badge : @"•") : nil;
                } else if (isSearch) {
                    UISearchTab *searchTab = [[UISearchTab alloc] initWithViewControllerProvider:^UIViewController *(__unused __kindof UITab *t) {
                        return vc;
                    }];
                    searchTab.title = labelsHidden ? @"" : (title.length ? title : searchTab.title);
                    if (image) searchTab.image = image;
                    if (@available(iOS 26.0, *)) {
                        searchTab.automaticallyActivatesSearch = searchProminent;
                    }
                    if (@available(iOS 26.1, *)) {
                        if (selectedImg) NSHCSetTabSelectedImage(searchTab, selectedImg);
                    }
                    if (badge) {
                        searchTab.badgeValue = badge.length ? badge : @"•";
                    }
                    tab = searchTab;
                } else {
                    self.tabIdSeq += 1;
                    NSString *ident = [NSString stringWithFormat:@"tab-%llu", (unsigned long long)self.tabIdSeq];
                    tab = [[UITab alloc] initWithTitle:(labelsHidden ? @"" : title)
                                                 image:image
                                            identifier:ident
                                viewControllerProvider:^UIViewController *(__unused __kindof UITab *t) {
                        return vc;
                    }];
                    if (@available(iOS 26.1, *)) {
                        if (selectedImg) NSHCSetTabSelectedImage(tab, selectedImg);
                    }
                    if (badge) {
                        tab.badgeValue = badge.length ? badge : @"•";
                    }
                }
                tab.userInfo = @(i);
                [tabs addObject:tab];
            }
            self.applyingFromModel = YES;
            self.tabController.tabs = tabs;
            if (selectedIndex >= 0 && selectedIndex < (NSInteger)tabs.count) {
                self.tabController.selectedTab = tabs[selectedIndex];
            }
            self.applyingFromModel = NO;
            [self syncContentScrollView];
            [self scheduleScrollViewResync];
        }
    } else if (@available(iOS 18.0, *)) {
        NSArray<UITab *> *tabs = self.tabController.tabs;
        if (selectedIndex >= 0 && selectedIndex < (NSInteger)tabs.count) {
            UITab *target = tabs[selectedIndex];
            if (self.tabController.selectedTab != target) {
                self.applyingFromModel = YES;
                self.tabController.selectedTab = target;
                self.applyingFromModel = NO;
                [self syncContentScrollView];
                [self scheduleScrollViewResync];
            }
        }
    }
}

#pragma mark - UITabBarControllerDelegate

- (void)tabBarController:(UITabBarController *)tabBarController
            didSelectTab:(UITab *)selectedTab
             previousTab:(UITab *)previousTab API_AVAILABLE(ios(18.0)) {
    if (self.applyingFromModel) return;
    [self syncContentScrollView];
    [self scheduleScrollViewResync];
    NSNumber *idx = [selectedTab.userInfo isKindOfClass:NSNumber.class] ? selectedTab.userInfo : nil;
    if (idx) {
        [self emitEvent:@{@"kind": @"change", @"index": idx}];
    }
}

- (void)detach {
    [NSNotificationCenter.defaultCenter removeObserver:self];
    UIViewController *owner = [self hostViewController] ?: self.ownerViewController;
    for (NSHCTabPlaceholderVC *vc in self.placeholders) {
        if (vc.hostedNav) {
            UIView *orig = [self.originalNavSuperviews objectForKey:vc.hostedNav];
            [vc releaseNavigationControllerToOwner:owner originalSuperview:orig];
        }
    }
    self.emit = NULL;
    self.rasterize = NULL;
    self.freeRgba = NULL;
    self.context = NULL;
    if (self.tabController.parentViewController) {
        [self.tabController willMoveToParentViewController:nil];
        [self.tabController.view removeFromSuperview];
        [self.tabController removeFromParentViewController];
    }
}

@end

void *nsh_tab_bar_create(void *ctx,
                         NSHCTabBarEmit emit,
                         NSHCTabSvgRasterize rasterize,
                         NSHCTabFreeRgba freeRgba) {
    NSHCTabBarHost *host = [[NSHCTabBarHost alloc] initWithFrame:CGRectMake(0, 0, 320, 84)];
    host.context = ctx;
    host.emit = emit;
    host.rasterize = rasterize;
    host.freeRgba = freeRgba;
    return (__bridge_retained void *)host;
}

void nsh_tab_bar_update(void *view, const uint8_t *data, size_t len) {
    NSHCTabBarHost *host = (__bridge NSHCTabBarHost *)view;
    NSString *json = [[NSString alloc] initWithBytes:data length:len encoding:NSUTF8StringEncoding];
    [host updateWithJSON:json];
}

void nsh_tab_bar_detach(void *view) {
    NSHCTabBarHost *host = (__bridge NSHCTabBarHost *)view;
    [host detach];
}
