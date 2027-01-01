#import "nav_header.h"

// 仅同步组件库主动创建的返回项，保留宿主自行配置的定制返回按钮。
@interface NSHNavBackItem : UIBarButtonItem
@end
@implementation NSHNavBackItem
@end

// iOS 26+ 液态玻璃导航栏的共享底座在持续按住时会把标准 UIBarButtonItem 的前景色冲淡至几乎不可见。
// 用独立的 NSHNavGlassBarItem（initWithCustomView: UIButtonTypeCustom + glassButtonConfiguration，
// 并设置 hidesSharedBackground = YES）替代标准项渲染，同时完整代理原 UIBarButtonItem 的点击与菜单。
@interface NSHNavGlassBarItem : UIBarButtonItem
@property(nonatomic, strong) UIBarButtonItem *sourceItem;
@property(nonatomic, strong) UIButton *glassButton;
@property(nonatomic, assign) BOOL padSheet;
@property(nonatomic, assign) BOOL trailing;
@property(nonatomic, strong) UIColor *appliedColor;
@property(nonatomic, copy) NSString *appliedTitle;
@property(nonatomic, strong) UIImage *appliedImage;
@property(nonatomic, assign) BOOL appliedEnabled;
@end

@implementation NSHNavGlassBarItem
- (void)handlePrimaryAction:(id)sender {
    UIBarButtonItem *src = self.sourceItem;
    if (!src || !src.enabled) return;
    if (src.target && src.action) {
        [UIApplication.sharedApplication sendAction:src.action to:src.target from:src forEvent:nil];
    }
}

+ (instancetype)itemWrapping:(UIBarButtonItem *)source
                       color:(UIColor *)color
                    padSheet:(BOOL)padSheet
                    trailing:(BOOL)trailing {
    UIButton *btn = [UIButton buttonWithType:UIButtonTypeCustom];
    UIView *customView = btn;
    if (padSheet) {
        UIView *wrap = [[UIView alloc] initWithFrame:CGRectZero];
        wrap.backgroundColor = UIColor.clearColor;
        [wrap addSubview:btn];
        customView = wrap;
    }
    NSHNavGlassBarItem *wrapped = [[NSHNavGlassBarItem alloc] initWithCustomView:customView];
    wrapped.sourceItem = source;
    wrapped.glassButton = btn;
    wrapped.padSheet = padSheet;
    wrapped.trailing = trailing;
    if (@available(iOS 26.0, *)) {
        wrapped.hidesSharedBackground = YES;
    }
    [btn addTarget:wrapped
            action:@selector(handlePrimaryAction:)
  forControlEvents:UIControlEventPrimaryActionTriggered];
    [wrapped syncWithColor:color];
    return wrapped;
}

- (void)syncWithColor:(UIColor *)color {
    UIBarButtonItem *src = self.sourceItem;
    UIButton *btn = self.glassButton;
    if (!src || !btn) return;

    NSString *title = src.title ?: @"";
    UIImage *image = src.image;
    BOOL enabled = src.enabled;
    self.enabled = enabled;
    btn.enabled = enabled;
    NSString *a11yLabel = src.accessibilityLabel.length ? src.accessibilityLabel : title;
    self.accessibilityLabel = a11yLabel;
    btn.accessibilityLabel = a11yLabel;
    self.accessibilityIdentifier = src.accessibilityIdentifier;
    btn.accessibilityIdentifier = src.accessibilityIdentifier;
    if (src.menu) {
        btn.menu = src.menu;
        btn.showsMenuAsPrimaryAction = YES;
    } else if (btn.menu) {
        btn.menu = nil;
        btn.showsMenuAsPrimaryAction = NO;
    }

    UIColor *fg = enabled ? color : UIColor.tertiaryLabelColor;
    BOOL needsConfig = !btn.configuration ||
                       ![self.appliedColor isEqual:fg] ||
                       ![self.appliedTitle isEqualToString:title] ||
                       self.appliedImage != image ||
                       self.appliedEnabled != enabled;
    if (!needsConfig) return;

    if (@available(iOS 26.0, *)) {
        UIButtonConfiguration *cfg = [UIButtonConfiguration glassButtonConfiguration];
        cfg.baseForegroundColor = fg;
        cfg.cornerStyle = UIButtonConfigurationCornerStyleCapsule;
        if (image) {
            cfg.image = [image imageWithTintColor:fg renderingMode:UIImageRenderingModeAlwaysOriginal];
        }
        if (title.length > 0) {
            NSDictionary *attrs = @{
                NSForegroundColorAttributeName: fg,
                NSFontAttributeName: [UIFont systemFontOfSize:self.padSheet ? 16.0 : 17.0 weight:UIFontWeightMedium],
            };
            cfg.attributedTitle = [[NSAttributedString alloc] initWithString:title attributes:attrs];
            // iPadOS Sheet 顶栏更紧凑，保持 36pt 高度；iPhone 保持系统原生 44pt 液态玻璃胶囊。
            cfg.contentInsets = self.padSheet
                ? NSDirectionalEdgeInsetsMake(7.0, 14.0, 7.0, 14.0)
                : NSDirectionalEdgeInsetsMake(10.0, 16.0, 10.0, 16.0);
        } else {
            CGFloat inset = self.padSheet ? 8.0 : 11.0;
            cfg.contentInsets = NSDirectionalEdgeInsetsMake(inset, inset, inset, inset);
        }
        if (image && title.length > 0) {
            cfg.imagePadding = 5.0;
        }
        btn.configuration = cfg;
        btn.tintColor = fg;
        [btn sizeToFit];
        CGRect b = btn.bounds;
        CGFloat minH = self.padSheet ? 36.0 : 44.0;
        if (title.length == 0) {
            CGFloat side = MAX(minH, MAX(b.size.width, b.size.height));
            b.size = CGSizeMake(side, side);
        } else if (b.size.height < minH) {
            b.size.height = minH;
        }
        if (self.padSheet && self.customView && self.customView != btn) {
            CGFloat topPad = 4.0;
            CGFloat sidePad = 6.0;
            self.customView.bounds = CGRectMake(0, 0, b.size.width + sidePad, b.size.height + topPad);
            btn.frame = CGRectMake(self.trailing ? 0.0 : sidePad, topPad, b.size.width, b.size.height);
        } else {
            btn.bounds = b;
        }
    }
    self.tintColor = fg;
    self.appliedColor = fg;
    self.appliedTitle = title;
    self.appliedImage = image;
    self.appliedEnabled = enabled;
}
@end

static BOOL NSHIsStandardBarItemEligibleForGlassWrap(UIBarButtonItem *button) {
    if (!button || button.customView) return NO;
    if ([button isKindOfClass:NSHNavGlassBarItem.class]) return NO;
    // NSHListCompactItem 交由 table.m 做大标题折叠/展开玻璃形变过渡，避免打断系统动画。
    if ([NSStringFromClass(button.class) isEqualToString:@"NSHListCompactItem"]) return NO;
    return button.title.length > 0 || button.image != nil;
}

static BOOL NSHIsSheetPage(UIViewController *page) {
    UIViewController *root = page;
    while (root.parentViewController) root = root.parentViewController;
    return root.presentingViewController != nil && root.sheetPresentationController != nil;
}

static NSArray<UIBarButtonItem *> *NSHSyncBarItemArray(NSArray<UIBarButtonItem *> *items,
                                                       UIColor *color,
                                                       BOOL wrapGlass,
                                                       BOOL padSheet,
                                                       BOOL trailing,
                                                       BOOL *changedOut) {
    if (!items.count) return items;
    NSMutableArray<UIBarButtonItem *> *next = [NSMutableArray arrayWithCapacity:items.count];
    BOOL changed = NO;
    for (UIBarButtonItem *button in items) {
        if ([button isKindOfClass:NSHNavGlassBarItem.class]) {
            [(NSHNavGlassBarItem *)button syncWithColor:color];
            [next addObject:button];
            continue;
        }
        // 仅在 NativeSheet 导航栏中包装标准 UIBarButtonItem，解决 Sheet 内长按按钮前景色发白；
        // 常规导航页保留 UIKit 原生项，避免大标题折叠联动刷新标题栏时打断玻璃过渡动画或触发右侧按钮重挂。
        if (wrapGlass && NSHIsStandardBarItemEligibleForGlassWrap(button)) {
            [next addObject:[NSHNavGlassBarItem itemWrapping:button color:color padSheet:padSheet trailing:trailing]];
            changed = YES;
            continue;
        }
        if (![button.tintColor isEqual:color]) {
            button.tintColor = color;
        }
        // 图标加文字等导航项使用自定义 UIButton，单独锁定前景色与符号着色。
        if ([button.customView isKindOfClass:UIButton.class]) {
            UIButton *custom = (UIButton *)button.customView;
            if (![custom.tintColor isEqual:color]) custom.tintColor = color;
            UIButtonConfiguration *config = custom.configuration;
            if (config && (![config.baseForegroundColor isEqual:color] ||
                    (config.image.isSymbolImage && config.image.renderingMode != UIImageRenderingModeAlwaysOriginal))) {
                config.baseForegroundColor = color;
                if (config.title.length > 0) {
                    config.attributedTitle = [[NSAttributedString alloc]
                        initWithString:config.title
                            attributes:@{NSForegroundColorAttributeName: color}];
                }
                if (config.image.isSymbolImage) {
                    config.image = [config.image imageWithTintColor:color renderingMode:UIImageRenderingModeAlwaysOriginal];
                }
                custom.configuration = config;
            }
        }
        [next addObject:button];
    }
    if (changedOut) *changedOut = changed;
    return next;
}

void NSHSyncNavigationHeaderTint(UIViewController *page, UIColor *color, BOOL tintHeader, BOOL alignLeading) {
    UINavigationItem *item = page.navigationItem;
    if (!item) return;
    if (@available(iOS 26.0, *)) {
        if (!tintHeader || !color) return;
        UINavigationBar *bar = page.navigationController.navigationBar;
        // UIKit 在推入时缓存返回项的外观。主题变化或页面推入后按当前主色重新提供返回项。
        NSArray<UINavigationItem *> *targets = (bar.topItem == item && bar.backItem) ? @[item, bar.backItem] : @[item];
        for (UINavigationItem *target in targets) {
            UIBarButtonItem *back = target.backBarButtonItem;
            if (back && (![back isKindOfClass:NSHNavBackItem.class] || [back.tintColor isEqual:color])) continue;
            NSHNavBackItem *next = [[NSHNavBackItem alloc] initWithTitle:target.backButtonTitle
                                                                   style:UIBarButtonItemStylePlain
                                                                  target:nil
                                                                  action:nil];
            next.tintColor = color;
            target.backBarButtonItem = next;
        }
        BOOL isSheet = NSHIsSheetPage(page);
        BOOL padSheet = isSheet && UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad;
        BOOL leftChanged = NO;
        NSArray<UIBarButtonItem *> *leftNext = NSHSyncBarItemArray(item.leftBarButtonItems, color, isSheet, padSheet, NO, &leftChanged);
        if (leftChanged) {
            item.leftBarButtonItems = leftNext;
        }
        BOOL rightChanged = NO;
        NSArray<UIBarButtonItem *> *rightNext = NSHSyncBarItemArray(item.rightBarButtonItems, color, isSheet, padSheet, YES, &rightChanged);
        if (rightChanged) {
            item.rightBarButtonItems = rightNext;
        }
    } else if (alignLeading) {
        // iOS 26 以下图文导航项使用 plainButtonConfiguration，默认带 12 pt 左侧内边距。
        // 去掉多余左缩进，使展开态图标与折叠态标准图片按钮及下方内容左缘对齐。
        BOOL updated = NO;
        for (UIBarButtonItem *button in item.leftBarButtonItems ?: @[]) {
            if (![button.customView isKindOfClass:UIButton.class]) continue;
            UIButton *custom = (UIButton *)button.customView;
            UIButtonConfiguration *config = custom.configuration;
            if (!config || !config.image || !config.title.length) continue;
            NSDirectionalEdgeInsets insets = config.contentInsets;
            if (insets.leading > 1.0) {
                insets.leading = 0.5;
                config.contentInsets = insets;
                custom.configuration = config;
                [custom sizeToFit];
                updated = YES;
            }
        }
        if (updated) {
            [page.navigationController.navigationBar setNeedsLayout];
        }
    }
}

static void *NSHNavHeaderKVO = &NSHNavHeaderKVO;

@interface NSHNavHeaderTintView : UIView
@property(nonatomic, strong) UIColor *headerTint;
@property(nonatomic, weak) UINavigationItem *observedItem;
@property(nonatomic, assign) BOOL detached;
@property(nonatomic, assign) BOOL syncing;
@end

@implementation NSHNavHeaderTintView
- (void)dealloc {
    [self stopObserving];
}

- (void)stopObserving {
    UINavigationItem *item = self.observedItem;
    if (!item) return;
    @try {
        [item removeObserver:self forKeyPath:@"leftBarButtonItems" context:NSHNavHeaderKVO];
        [item removeObserver:self forKeyPath:@"rightBarButtonItems" context:NSHNavHeaderKVO];
    } @catch (__unused NSException *e) {}
    self.observedItem = nil;
}

- (UIViewController *)navigationContentController {
    UIResponder *owner = self.nextResponder;
    while (owner && ![owner isKindOfClass:UIViewController.class]) {
        owner = owner.nextResponder;
    }
    UIViewController *vc = (UIViewController *)owner;
    while (vc && vc.parentViewController
           && ![vc.parentViewController isKindOfClass:UINavigationController.class]
           && ![vc.parentViewController isKindOfClass:UITabBarController.class]) {
        vc = vc.parentViewController;
    }
    return (vc && vc.navigationController) ? vc : nil;
}

- (void)sync {
    if (self.detached || self.syncing || !self.window || !self.headerTint) return;
    UIViewController *page = [self navigationContentController];
    UINavigationItem *item = page.navigationItem;
    if (!item) return;
    if (item != self.observedItem) {
        [self stopObserving];
        self.observedItem = item;
        [item addObserver:self forKeyPath:@"leftBarButtonItems" options:0 context:NSHNavHeaderKVO];
        [item addObserver:self forKeyPath:@"rightBarButtonItems" options:0 context:NSHNavHeaderKVO];
    }
    self.syncing = YES;
    NSHSyncNavigationHeaderTint(page, self.headerTint, YES, YES);
    self.syncing = NO;
}

- (void)observeValueForKeyPath:(NSString *)keyPath
                      ofObject:(id)object
                        change:(NSDictionary<NSKeyValueChangeKey, id> *)change
                       context:(void *)context {
    if (context != NSHNavHeaderKVO) {
        [super observeValueForKeyPath:keyPath ofObject:object change:change context:context];
        return;
    }
    if (!self.syncing && !self.detached && self.window) {
        [self sync];
    }
}

- (void)didMoveToWindow {
    [super didMoveToWindow];
    if (!self.window) {
        [self stopObserving];
        return;
    }
    [self sync];
    // 同一挂载批次中 NSH 会在稍后应用 header_left_items / header_right_items。
    __weak typeof(self) weak = self;
    dispatch_async(dispatch_get_main_queue(), ^{ [weak sync]; });
}

- (void)layoutSubviews {
    [super layoutSubviews];
    [self sync];
}
@end

UIView *NSHNavHeaderAnchor(void) {
    NSHNavHeaderTintView *anchor = [NSHNavHeaderTintView new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}

void NSHNavHeaderAnchorUpdate(UIView *view, uint32_t rgba) {
    if (![view isKindOfClass:NSHNavHeaderTintView.class]) return;
    NSHNavHeaderTintView *anchor = (NSHNavHeaderTintView *)view;
    UIColor *color = [UIColor colorWithRed:((rgba >> 24) & 255) / 255.0
                                     green:((rgba >> 16) & 255) / 255.0
                                      blue:((rgba >> 8) & 255) / 255.0
                                     alpha:(rgba & 255) / 255.0];
    if (![anchor.headerTint isEqual:color]) {
        anchor.headerTint = color;
    }
    [anchor sync];
    __weak NSHNavHeaderTintView *weak = anchor;
    dispatch_async(dispatch_get_main_queue(), ^{ [weak sync]; });
}

void NSHNavHeaderAnchorDetach(UIView *view) {
    if (![view isKindOfClass:NSHNavHeaderTintView.class]) return;
    NSHNavHeaderTintView *anchor = (NSHNavHeaderTintView *)view;
    anchor.detached = YES;
    [anchor stopObserving];
}

static void *NSHNavHeaderVisibilityKVO = &NSHNavHeaderVisibilityKVO;

@interface NSHNavHeaderVisibilityView : UIView
@property(nonatomic, assign) BOOL headerHidden;
@property(nonatomic, assign) BOOL detached;
@property(nonatomic, assign) BOOL syncing;
@property(nonatomic, weak) UINavigationBar *appliedBar;
@property(nonatomic, weak) UINavigationBar *observedBar;
@end

@implementation NSHNavHeaderVisibilityView
- (void)dealloc {
    [self restoreBar];
}

- (void)stopObserving {
    UINavigationBar *bar = self.observedBar;
    if (!bar) return;
    @try {
        [bar removeObserver:self forKeyPath:@"alpha" context:NSHNavHeaderVisibilityKVO];
    } @catch (__unused NSException *e) {}
    self.observedBar = nil;
}

- (void)observeBar:(UINavigationBar *)bar {
    if (bar == self.observedBar) return;
    [self stopObserving];
    if (!bar) return;
    self.observedBar = bar;
    [bar addObserver:self forKeyPath:@"alpha" options:0 context:NSHNavHeaderVisibilityKVO];
}

- (UIViewController *)navigationContentController {
    UIResponder *owner = self.nextResponder;
    while (owner && ![owner isKindOfClass:UIViewController.class]) {
        owner = owner.nextResponder;
    }
    UIViewController *vc = (UIViewController *)owner;
    while (vc && vc.parentViewController
           && ![vc.parentViewController isKindOfClass:UINavigationController.class]
           && ![vc.parentViewController isKindOfClass:UITabBarController.class]) {
        vc = vc.parentViewController;
    }
    return (vc && vc.navigationController) ? vc : nil;
}

- (void)restoreBar {
    [self stopObserving];
    UINavigationBar *bar = self.appliedBar;
    if (!bar) return;
    self.appliedBar = nil;
    self.syncing = YES;
    bar.userInteractionEnabled = YES;
    if (bar.alpha < 0.999) {
        [UIView animateWithDuration:0.18
                              delay:0
                            options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionCurveEaseOut
                         animations:^{ bar.alpha = 1.0; }
                         completion:nil];
    }
    self.syncing = NO;
}

- (void)applyAnimated:(BOOL)animated {
    if (self.detached || !self.window) return;
    UIViewController *page = [self navigationContentController];
    UINavigationBar *bar = page.navigationController.navigationBar;
    if (!bar) return;
    if (self.headerHidden && bar.topItem != page.navigationItem) return;
    [self observeBar:bar];
    self.appliedBar = bar;
    CGFloat targetAlpha = self.headerHidden ? 0.0 : 1.0;
    self.syncing = YES;
    bar.userInteractionEnabled = !self.headerHidden;
    if (animated && fabs(bar.alpha - targetAlpha) > 0.01) {
        [UIView animateWithDuration:0.22
                              delay:0
                            options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionCurveEaseInOut
                         animations:^{ bar.alpha = targetAlpha; }
                         completion:nil];
    } else {
        bar.alpha = targetAlpha;
    }
    self.syncing = NO;
}

- (void)observeValueForKeyPath:(NSString *)keyPath
                      ofObject:(id)object
                        change:(NSDictionary<NSKeyValueChangeKey, id> *)change
                       context:(void *)context {
    if (context != NSHNavHeaderVisibilityKVO) {
        [super observeValueForKeyPath:keyPath ofObject:object change:change context:context];
        return;
    }
    if (self.syncing || self.detached || !self.window || !self.headerHidden) return;
    // 状态栏隐藏触发 setNeedsStatusBarAppearanceUpdate 后，UIKit 会重新布局导航栏并重置 bar.alpha = 1。
    // 监听 alpha 变化并立即回压为 0，确保顶栏与状态栏始终同步保持隐藏。
    UIViewController *page = [self navigationContentController];
    UINavigationBar *bar = page.navigationController.navigationBar;
    if (bar && bar == object && bar.topItem == page.navigationItem && bar.alpha > 0.01) {
        self.syncing = YES;
        bar.alpha = 0.0;
        bar.userInteractionEnabled = NO;
        self.syncing = NO;
    }
}

- (void)didMoveToWindow {
    [super didMoveToWindow];
    if (!self.window) {
        [self restoreBar];
        return;
    }
    [self applyAnimated:NO];
}

- (void)layoutSubviews {
    [super layoutSubviews];
    if (!self.detached && self.window && self.headerHidden) {
        [self applyAnimated:NO];
    }
}
@end

UIView *NSHNavHeaderVisibilityAnchor(void) {
    NSHNavHeaderVisibilityView *anchor = [NSHNavHeaderVisibilityView new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}

void NSHNavHeaderVisibilityUpdate(UIView *view, BOOL hidden) {
    if (![view isKindOfClass:NSHNavHeaderVisibilityView.class]) return;
    NSHNavHeaderVisibilityView *anchor = (NSHNavHeaderVisibilityView *)view;
    anchor.headerHidden = hidden;
    [anchor applyAnimated:YES];
    // 与同一批次内的 statusBar 更新错开一帧再兜底同步一次，避免被 UIKit 状态栏动画覆盖。
    __weak NSHNavHeaderVisibilityView *weak = anchor;
    dispatch_async(dispatch_get_main_queue(), ^{
        [weak applyAnimated:YES];
    });
}

void NSHNavHeaderVisibilityDetach(UIView *view) {
    if (![view isKindOfClass:NSHNavHeaderVisibilityView.class]) return;
    NSHNavHeaderVisibilityView *anchor = (NSHNavHeaderVisibilityView *)view;
    anchor.detached = YES;
    [anchor restoreBar];
}
