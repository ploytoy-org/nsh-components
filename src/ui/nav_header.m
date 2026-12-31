#import "nav_header.h"

// 仅同步组件库主动创建的返回项，保留宿主自行配置的定制返回按钮。
@interface NSHNavBackItem : UIBarButtonItem
@end
@implementation NSHNavBackItem
@end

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
        for (NSArray<UIBarButtonItem *> *items in @[item.leftBarButtonItems ?: @[], item.rightBarButtonItems ?: @[]]) {
            for (UIBarButtonItem *button in items) {
                if (![button.tintColor isEqual:color]) {
                    button.tintColor = color;
                }
                // 图标加文字的导航项使用自定义 UIButton，单独设置前景色与符号着色。
                if ([button.customView isKindOfClass:UIButton.class]) {
                    UIButton *custom = (UIButton *)button.customView;
                    if (![custom.tintColor isEqual:color]) custom.tintColor = color;
                    UIButtonConfiguration *config = custom.configuration;
                    if (config && (![config.baseForegroundColor isEqual:color] ||
                            (config.image.isSymbolImage && config.image.renderingMode != UIImageRenderingModeAlwaysOriginal))) {
                        config.baseForegroundColor = color;
                        if (config.image.isSymbolImage) {
                            config.image = [config.image imageWithTintColor:color renderingMode:UIImageRenderingModeAlwaysOriginal];
                        }
                        custom.configuration = config;
                    }
                }
            }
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

@interface NSHNavHeaderVisibilityView : UIView
@property(nonatomic, assign) BOOL headerHidden;
@property(nonatomic, assign) BOOL detached;
@property(nonatomic, weak) UINavigationBar *appliedBar;
@end

@implementation NSHNavHeaderVisibilityView
- (void)dealloc {
    [self restoreBar];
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
    UINavigationBar *bar = self.appliedBar;
    if (!bar) return;
    self.appliedBar = nil;
    bar.userInteractionEnabled = YES;
    if (bar.alpha < 0.999) {
        [UIView animateWithDuration:0.18
                              delay:0
                            options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionCurveEaseOut
                         animations:^{ bar.alpha = 1.0; }
                         completion:nil];
    }
}

- (void)applyAnimated:(BOOL)animated {
    if (self.detached || !self.window) return;
    UIViewController *page = [self navigationContentController];
    UINavigationBar *bar = page.navigationController.navigationBar;
    if (!bar) return;
    if (self.headerHidden && bar.topItem != page.navigationItem) return;
    self.appliedBar = bar;
    CGFloat targetAlpha = self.headerHidden ? 0.0 : 1.0;
    bar.userInteractionEnabled = !self.headerHidden;
    if (animated) {
        [UIView animateWithDuration:0.22
                              delay:0
                            options:UIViewAnimationOptionBeginFromCurrentState | UIViewAnimationOptionCurveEaseInOut
                         animations:^{ bar.alpha = targetAlpha; }
                         completion:nil];
    } else {
        bar.alpha = targetAlpha;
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
@end

UIView *NSHNavHeaderVisibilityAnchor(void) {
    NSHNavHeaderVisibilityView *anchor = [NSHNavHeaderVisibilityView new];
    anchor.userInteractionEnabled = NO;
    return anchor;
}

void NSHNavHeaderVisibilityUpdate(UIView *view, BOOL hidden) {
    if (![view isKindOfClass:NSHNavHeaderVisibilityView.class]) return;
    NSHNavHeaderVisibilityView *anchor = (NSHNavHeaderVisibilityView *)view;
    if (anchor.headerHidden == hidden && anchor.appliedBar != nil) return;
    anchor.headerHidden = hidden;
    [anchor applyAnimated:YES];
}

void NSHNavHeaderVisibilityDetach(UIView *view) {
    if (![view isKindOfClass:NSHNavHeaderVisibilityView.class]) return;
    NSHNavHeaderVisibilityView *anchor = (NSHNavHeaderVisibilityView *)view;
    anchor.detached = YES;
    [anchor restoreBar];
}
