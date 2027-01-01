#import "native_sheet.h"

extern BOOL NSHCToastSwipe(UIGestureRecognizer *gesture);
extern BOOL NSHCToastHit(UIView *hit);

@interface NSHCSheetBackdropAnchor : UIView
@property(nonatomic, strong) UIView *backdrop;
@end

@implementation NSHCSheetBackdropAnchor
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self.backdrop removeFromSuperview];
    self.backdrop = nil;
    UIWindow *window = self.window;
    if (!window) return;
    if (@available(iOS 26.0, *)) return;

    // NSH 将页面底色同步给 UIWindow。iOS 15–18 的大档位会缩小整个呈现页，
    // 并把状态栏文字切为白色。让缩小后露出的区域为黑色，保留宿主窗口原色。
    UIView *backdrop = [[UIView alloc] initWithFrame:window.bounds];
    backdrop.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
    backdrop.backgroundColor = UIColor.blackColor;
    backdrop.userInteractionEnabled = NO;
    [window insertSubview:backdrop atIndex:0];
    self.backdrop = backdrop;
}
@end

UIView *NSHSheetBackdropAnchor(void) {
    NSHCSheetBackdropAnchor *anchor = [NSHCSheetBackdropAnchor new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}

// NSH 的触摸响应者能保留后续事件，但 UIKit 的 Sheet 拖动仍可同时开始。
// 命中控件时立即识别，只阻止外层的平移，不取消控件自己的触摸。
@interface NSHCSheetControlDrag : UILongPressGestureRecognizer <UIGestureRecognizerDelegate>
@end

@implementation NSHCSheetControlDrag
- (BOOL)canPreventGestureRecognizer:(UIGestureRecognizer *)other {
    return [other isKindOfClass:UIPanGestureRecognizer.class] && !NSHCToastSwipe(other) &&
           [self.view isDescendantOfView:other.view];
}

static BOOL enabledThumb(UIView *view) {
    UIAccessibilityTraits traits = view.accessibilityTraits;
    return (traits & UIAccessibilityTraitAdjustable) && !(traits & UIAccessibilityTraitNotEnabled)
        && !view.hidden && view.alpha > 0.01;
}

- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
    UIView *hit = touch.view;
    if (!hit || [hit isKindOfClass:UIScrollView.class]) return NO;
    if (NSHCToastHit(hit)) return YES;
    if ([hit isKindOfClass:UISlider.class]) return ((UISlider *)hit).enabled;
    if (enabledThumb(hit)) return YES;
    // NSH 色区与通道滑块直接包含调节柄。普通 Slider 的调节柄位于
    // 指示条上，指示条沿轨道铺满一轴，另一轴比触摸区窄。
    for (UIView *part in hit.subviews) {
        if (part.hidden || part.alpha <= 0.01) continue;
        if (enabledThumb(part)) return YES;
        CGSize rail = part.bounds.size, track = hit.bounds.size;
        if (!((rail.width == track.width && rail.height < track.height) ||
              (rail.height == track.height && rail.width < track.width))) continue;
        for (UIView *thumb in part.subviews) {
            if (enabledThumb(thumb)) return YES;
        }
    }
    return NO;
}
@end

// 标记由 NativeSheet 自动注入的默认关闭按钮，避免覆盖业务页面自行配置的右上角导航项。
@interface NSHCSheetCloseItem : UIBarButtonItem
@property(nonatomic, strong) UIButton *closeButton;
@end
@implementation NSHCSheetCloseItem
@end

static void *NSHCSheetCloseKVO = &NSHCSheetCloseKVO;

@interface NSHCSheetAnchor : NSHCSheetBackdropAnchor
@property(nonatomic, strong) NSHCSheetControlDrag *drag;
@property(nonatomic, assign) void *context;
@property(nonatomic, assign) NSHSheetEmit emit;
@property(nonatomic, assign) BOOL form;
@property(nonatomic, assign) BOOL showClose;
@property(nonatomic, copy) NSString *closeLabel;
@property(nonatomic, strong) UIColor *closeTint;
@property(nonatomic, weak) UINavigationController *observedNav;
@property(nonatomic, strong) NSHashTable<UINavigationItem *> *observedItems;
@property(nonatomic, assign) BOOL syncingClose;
@end

@implementation NSHCSheetAnchor
- (instancetype)initWithFrame:(CGRect)frame {
    if (!(self = [super initWithFrame:frame])) return nil;
    _showClose = YES;
    _closeLabel = @"关闭";
    _observedItems = [NSHashTable weakObjectsHashTable];
    return self;
}

- (void)dealloc {
    [self stopObservingClose];
}

- (void)stopObservingClose {
    UINavigationController *nav = self.observedNav;
    if (nav) {
        @try {
            [nav removeObserver:self forKeyPath:@"viewControllers" context:NSHCSheetCloseKVO];
        } @catch (__unused NSException *e) {}
        self.observedNav = nil;
    }
    for (UINavigationItem *item in self.observedItems.allObjects) {
        @try {
            [item removeObserver:self forKeyPath:@"rightBarButtonItems" context:NSHCSheetCloseKVO];
        } @catch (__unused NSException *e) {}
    }
    [self.observedItems removeAllObjects];
}

- (UIViewController *)sheetOwnerController {
    UIView *content = self.superview;
    while (content && ![content.nextResponder isKindOfClass:UIViewController.class]) {
        content = content.superview;
    }
    if (!content || [content isKindOfClass:UIWindow.class]) return nil;
    UIViewController *owner = (UIViewController *)content.nextResponder;
    while (owner.parentViewController) owner = owner.parentViewController;
    return owner;
}

- (UINavigationController *)findNavigationControllerIn:(UIViewController *)root {
    if (!root) return nil;
    if ([root isKindOfClass:UINavigationController.class]) return (UINavigationController *)root;
    for (UIViewController *child in root.childViewControllers) {
        UINavigationController *found = [self findNavigationControllerIn:child];
        if (found) return found;
    }
    return nil;
}

- (void)handleClosePressed:(id)sender {
    if (self.emit) self.emit(self.context);
}

- (UIImage *)closeSymbolImage {
    BOOL isPad = UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad;
    UIImageSymbolConfiguration *symCfg =
        [UIImageSymbolConfiguration configurationWithPointSize:isPad ? 15.5 : 17.0
                                                        weight:UIImageSymbolWeightMedium
                                                         scale:UIImageSymbolScaleMedium];
    UIImage *base = [UIImage systemImageNamed:@"xmark" withConfiguration:symCfg];
    if (!base) base = [UIImage systemImageNamed:@"xmark"];
    if (!base) return nil;
    // iOS 26+ 液态玻璃导航按钮按下时会高亮发白并冲淡模板图标，显式使用 AlwaysOriginal 锁定前景色。
    if (self.closeTint) {
        return [base imageWithTintColor:self.closeTint renderingMode:UIImageRenderingModeAlwaysOriginal];
    }
    return base;
}

- (void)applyCloseButtonAppearance:(UIButton *)button {
    if (@available(iOS 26.0, *)) {
        BOOL isPad = UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad;
        UIButtonConfiguration *cfg = [UIButtonConfiguration glassButtonConfiguration];
        cfg.image = [self closeSymbolImage];
        cfg.baseForegroundColor = self.closeTint;
        cfg.cornerStyle = UIButtonConfigurationCornerStyleCapsule;
        // iPadOS Sheet 顶栏更紧凑，采用 36x36 圆形按钮；iPhone 采用 44x44。
        CGFloat inset = isPad ? 8.0 : 11.0;
        CGFloat minSide = isPad ? 36.0 : 44.0;
        cfg.contentInsets = NSDirectionalEdgeInsetsMake(inset, inset, inset, inset);
        button.configuration = cfg;
        button.tintColor = self.closeTint;
        [button sizeToFit];
        CGFloat side = MAX(minSide, MAX(button.bounds.size.width, button.bounds.size.height));
        button.bounds = CGRectMake(0, 0, side, side);
    }
}

- (NSHCSheetCloseItem *)makeCloseItem {
    NSHCSheetCloseItem *item;
    NSString *label = self.closeLabel.length ? self.closeLabel : @"关闭";
    if (@available(iOS 26.0, *)) {
        // iOS 26+ UINavigationBar 默认共享玻璃底座在持续按住时会叠加发白淡化，导致按钮前景几乎消失。
        // 隐藏共享底座（hidesSharedBackground = YES），改用 UIButtonTypeCustom + glassButtonConfiguration，
        // 与系统原生液态玻璃按钮（Button 页已验证）保持一致的质感、按压缩放与持续高对比前景色。
        UIButton *button = [UIButton buttonWithType:UIButtonTypeCustom];
        [self applyCloseButtonAppearance:button];
        [button addTarget:self
                   action:@selector(handleClosePressed:)
         forControlEvents:UIControlEventPrimaryActionTriggered];
        button.accessibilityLabel = label;
        button.accessibilityIdentifier = @"nsh.sheet.close";
        UIView *customView = button;
        if (UIDevice.currentDevice.userInterfaceIdiom == UIUserInterfaceIdiomPad) {
            // iPadOS 26+ Sheet 导航栏右侧与顶部外边距较窄，通过容器预留右上留白，避免按钮贴紧弹窗圆角。
            CGFloat side = CGRectGetWidth(button.bounds);
            CGFloat rightPad = 6.0;
            CGFloat topPad = 4.0;
            UIView *wrap = [[UIView alloc] initWithFrame:CGRectMake(0, 0, side + rightPad, side + topPad)];
            wrap.backgroundColor = UIColor.clearColor;
            button.frame = CGRectMake(0, topPad, side, side);
            [wrap addSubview:button];
            customView = wrap;
        }
        item = [[NSHCSheetCloseItem alloc] initWithCustomView:customView];
        item.closeButton = button;
        item.hidesSharedBackground = YES;
        item.accessibilityLabel = label;
    } else {
        item = [[NSHCSheetCloseItem alloc] initWithTitle:label
                                                   style:UIBarButtonItemStylePlain
                                                  target:self
                                                  action:@selector(handleClosePressed:)];
        item.accessibilityLabel = label;
    }
    item.accessibilityIdentifier = @"nsh.sheet.close";
    if (self.closeTint) item.tintColor = self.closeTint;
    return item;
}

- (void)syncCloseItemForNavigationItem:(UINavigationItem *)navItem {
    if (!navItem || self.syncingClose) return;
    if (![self.observedItems containsObject:navItem]) {
        [navItem addObserver:self forKeyPath:@"rightBarButtonItems" options:0 context:NSHCSheetCloseKVO];
        [self.observedItems addObject:navItem];
    }
    NSArray<UIBarButtonItem *> *current = navItem.rightBarButtonItems ?: @[];
    NSMutableArray<UIBarButtonItem *> *custom = [NSMutableArray array];
    NSHCSheetCloseItem *existing = nil;
    for (UIBarButtonItem *item in current) {
        if ([item isKindOfClass:NSHCSheetCloseItem.class]) {
            if (!existing) existing = (NSHCSheetCloseItem *)item;
        } else {
            [custom addObject:item];
        }
    }
    self.syncingClose = YES;
    if (!self.showClose || custom.count > 0) {
        // 页面已定制右上角按钮或显式关闭默认按钮时，仅清除我们注入的项，绝不覆盖自定义项。
        if (current.count != custom.count) {
            navItem.rightBarButtonItems = custom;
        }
    } else if (existing && current.count == 1) {
        NSString *label = self.closeLabel.length ? self.closeLabel : @"关闭";
        if (@available(iOS 26.0, *)) {
            if (![existing.accessibilityLabel isEqualToString:label]) {
                existing.accessibilityLabel = label;
                (existing.closeButton ?: existing.customView).accessibilityLabel = label;
            }
        } else {
            if (![existing.title isEqualToString:label]) {
                existing.title = label;
                existing.accessibilityLabel = label;
            }
        }
        if (self.closeTint && ![existing.tintColor isEqual:self.closeTint]) {
            existing.tintColor = self.closeTint;
            if (@available(iOS 26.0, *)) {
                UIButton *btn = existing.closeButton ?: ([existing.customView isKindOfClass:UIButton.class] ? (UIButton *)existing.customView : nil);
                if (btn) {
                    [self applyCloseButtonAppearance:btn];
                } else {
                    existing.image = [self closeSymbolImage];
                }
            }
        }
    } else {
        navItem.rightBarButtonItems = @[[self makeCloseItem]];
    }
    self.syncingClose = NO;
}

- (void)syncCloseButtons {
    if (!self.window || !self.emit) return;
    UIViewController *owner = [self sheetOwnerController];
    UINavigationController *nav = [self findNavigationControllerIn:owner];
    if (nav != self.observedNav) {
        [self stopObservingClose];
        self.observedNav = nav;
        if (nav) {
            [nav addObserver:self forKeyPath:@"viewControllers" options:0 context:NSHCSheetCloseKVO];
        }
    }
    if (!nav) return;
    for (UIViewController *vc in nav.viewControllers) {
        [self syncCloseItemForNavigationItem:vc.navigationItem];
    }
}

- (void)observeValueForKeyPath:(NSString *)keyPath
                      ofObject:(id)object
                        change:(NSDictionary<NSKeyValueChangeKey, id> *)change
                       context:(void *)context {
    if (context != NSHCSheetCloseKVO) {
        [super observeValueForKeyPath:keyPath ofObject:object change:change context:context];
        return;
    }
    if (self.syncingClose || !self.window || !self.emit) return;
    if ([keyPath isEqualToString:@"rightBarButtonItems"] && [object isKindOfClass:UINavigationItem.class]) {
        [self syncCloseItemForNavigationItem:(UINavigationItem *)object];
    } else if ([keyPath isEqualToString:@"viewControllers"]) {
        [self syncCloseButtons];
    }
}

- (void)configureSheetPresentation {
    UIViewController *owner = [self sheetOwnerController];
    if (!owner) return;
    // 在 presentViewController 开始转场之前提前锁定与 NSH 一致的 modalPresentationStyle
    // 及 prefersEdgeAttachedInCompactHeight，避免横屏紧凑高度下先按全宽开始弹出动画、
    // 进入 window 后再切为贴底居中导致明显的“宽→窄”收缩跳变。
    if (!owner.presentingViewController) {
        UIModalPresentationStyle style = self.form ? UIModalPresentationFormSheet : UIModalPresentationPageSheet;
        if (owner.modalPresentationStyle != style) {
            owner.modalPresentationStyle = style;
        }
    }
    UISheetPresentationController *sheet = owner.sheetPresentationController;
    if (sheet && !sheet.prefersEdgeAttachedInCompactHeight) {
        sheet.prefersEdgeAttachedInCompactHeight = YES;
    }
}

- (void)updateConfig:(NSDictionary *)config {
    if (![config isKindOfClass:NSDictionary.class]) return;
    if ([config[@"form"] isKindOfClass:NSNumber.class]) {
        self.form = [config[@"form"] boolValue];
    }
    if ([config[@"showClose"] isKindOfClass:NSNumber.class]) {
        self.showClose = [config[@"showClose"] boolValue];
    }
    if ([config[@"closeLabel"] isKindOfClass:NSString.class]) {
        self.closeLabel = config[@"closeLabel"];
    }
    if ([config[@"tintColor"] isKindOfClass:NSNumber.class]) {
        unsigned rgba = [config[@"tintColor"] unsignedIntValue];
        self.closeTint = [UIColor colorWithRed:((rgba >> 24) & 255) / 255.0
                                         green:((rgba >> 16) & 255) / 255.0
                                          blue:((rgba >> 8) & 255) / 255.0
                                         alpha:(rgba & 255) / 255.0];
    }
    [self configureSheetPresentation];
    [self syncCloseButtons];
}

- (void)didMoveToSuperview {
    [super didMoveToSuperview];
    if (self.superview) {
        [self configureSheetPresentation];
    }
}

- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self.drag.view removeGestureRecognizer:self.drag];
    self.drag = nil;
    if (!self.window) {
        [self stopObservingClose];
        return;
    }
    // 锚点自己的宿主尺寸为零。只在它所属的 Sheet 内容视图上监听。
    UIView *content = self.superview;
    while (content && ![content.nextResponder isKindOfClass:UIViewController.class]) {
        content = content.superview;
    }
    if (!content || [content isKindOfClass:UIWindow.class]) return;
    [self configureSheetPresentation];

    NSHCSheetControlDrag *drag = [[NSHCSheetControlDrag alloc] initWithTarget:nil action:NULL];
    drag.minimumPressDuration = 0;
    drag.cancelsTouchesInView = NO;
    drag.delaysTouchesEnded = NO;
    drag.delegate = drag;
    [content addGestureRecognizer:drag];
    self.drag = drag;

    [self syncCloseButtons];
    // 同一批挂载内 nav_stack 的子页可能在稍后的主线程回合才挂到 UINavigationController。
    __weak typeof(self) weak = self;
    dispatch_async(dispatch_get_main_queue(), ^{ [weak syncCloseButtons]; });
}
@end

UIView *NSHSheetAnchor(void *ctx, NSHSheetEmit emit) {
    NSHCSheetAnchor *anchor = [NSHCSheetAnchor new];
    anchor.userInteractionEnabled = NO;
    anchor.context = ctx;
    anchor.emit = emit;
    return anchor;
}

void NSHSheetAnchorUpdate(UIView *view, const uint8_t *bytes, size_t len) {
    if (![view isKindOfClass:NSHCSheetAnchor.class] || !bytes || !len) return;
    NSDictionary *config = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:bytes length:len]
                                                           options:0
                                                             error:nil];
    [(NSHCSheetAnchor *)view updateConfig:config];
}

void NSHSheetAnchorDetach(UIView *view) {
    if (![view isKindOfClass:NSHCSheetAnchor.class]) return;
    NSHCSheetAnchor *anchor = (NSHCSheetAnchor *)view;
    anchor.emit = NULL;
    anchor.context = NULL;
    [anchor stopObservingClose];
}
