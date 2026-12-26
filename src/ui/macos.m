#import <AppKit/AppKit.h>

typedef void (^NshAppKitEvent)(NSString *, NSString *);

static NSColor *rgba(uint32_t value) {
    return [NSColor colorWithSRGBRed:(value >> 24) / 255. green:((value >> 16) & 255) / 255.
                                blue:((value >> 8) & 255) / 255. alpha:(value & 255) / 255.];
}

static NSImage *symbol(id name) {
    if (@available(macOS 11, *)) {
        if ([name isKindOfClass:NSString.class] && [name length])
            return [NSImage imageWithSystemSymbolName:name accessibilityDescription:nil];
    }
    return nil;
}

static NSImage *swatch(NSNumber *rgb) {
    return [NSImage imageWithSize:NSMakeSize(16, 16) flipped:NO drawingHandler:^BOOL(NSRect rect) {
        [rgba((rgb.unsignedIntValue << 8) | 255) setFill];
        NSBezierPath *path = [NSBezierPath bezierPathWithOvalInRect:NSInsetRect(rect, 1, 1)];
        [path fill];
        [NSColor.separatorColor setStroke];
        [path stroke];
        return YES;
    }];
}

@interface NshAppKitControl : NSView
@property(nonatomic, copy) NshAppKitEvent emit;
@property(nonatomic, strong) NSControl *control;
@property(nonatomic, strong) NSMutableDictionary *props;
@property(nonatomic, strong) NSMenu *trackingMenu;
@property(nonatomic) BOOL pending;
@end

@implementation NshAppKitControl
- (instancetype)initWithKind:(NSString *)kind emit:(NshAppKitEvent)emit {
    if (!(self = [super initWithFrame:NSZeroRect])) return nil;
    _emit = [emit copy];
    _props = [NSMutableDictionary dictionary];
    if ([kind isEqual:@"switch"]) {
        _control = [NSSwitch new];
    } else if ([kind isEqual:@"slider"]) {
        NSSlider *slider = [NSSlider sliderWithValue:0 minValue:0 maxValue:100 target:nil action:nil];
        slider.vertical = NO;
        slider.continuous = YES;
        _control = slider;
    } else {
        NSButton *button = [NSButton buttonWithTitle:@"" target:nil action:nil];
        if ([kind isEqual:@"select"]) {
            // 可见内容交给 Rust 的自定义触发器，透明按钮提供键盘、点击和辅助功能。
            button.bordered = NO;
            button.transparent = YES;
            [button setAccessibilityRole:NSAccessibilityPopUpButtonRole];
        }
        _control = button;
    }
    _control.target = self;
    _control.action = @selector(activate:);
    [self addSubview:_control];
    return self;
}

- (void)layout {
    [super layout];
    NSRect rect = self.bounds;
    if ([_control isKindOfClass:NSSwitch.class] || [_control isKindOfClass:NSSlider.class]) {
        NSSize size = _control.intrinsicContentSize;
        if (size.height > 0) rect.size.height = MIN(size.height, NSHeight(rect));
        if ([_control isKindOfClass:NSSwitch.class] && size.width > 0)
            rect.size.width = MIN(size.width, NSWidth(rect));
        rect.origin = NSMakePoint(round(NSMidX(self.bounds) - rect.size.width / 2),
                                  round(NSMidY(self.bounds) - rect.size.height / 2));
    }
    _control.frame = rect;
}

- (void)setProp:(NSString *)name value:(id)value {
    _props[name] = value;
    if ([name isEqual:@"state"]) {
        _control.enabled = ![value[@"disabled"] boolValue];
        _control.accessibilityLabel = value[@"title"];
        if (!_control.enabled || !value) [_trackingMenu cancelTracking];
    } else if ([name isEqual:@"disabled"]) {
        _control.enabled = ![value boolValue];
    } else if ([name isEqual:@"value"]) {
        // 第二项为受控值的重发序号。宿主拒绝变更时也要恢复原值。
        if ([_control isKindOfClass:NSSwitch.class]) {
            ((NSSwitch *)_control).state = [value[0] boolValue] ? NSControlStateValueOn : NSControlStateValueOff;
        } else {
            _control.doubleValue = [value[0] doubleValue];
        }
    } else if ([name isEqual:@"label"]) {
        _control.accessibilityLabel = value;
        if ([_control isKindOfClass:NSButton.class]) ((NSButton *)_control).title = value ?: @"";
    } else if ([_control isKindOfClass:NSSlider.class]) {
        ((NSSlider *)_control).trackFillColor = rgba([_props[@"color"] unsignedIntValue]);
    } else if ([_control isKindOfClass:NSButton.class]) {
        NSButton *button = (NSButton *)_control;
        NSInteger style = [_props[@"style"] integerValue];
        BOOL filled = style == 2 || style == 3;
        button.image = symbol(_props[@"symbol"]);
        button.imagePosition = button.image ? NSImageLeading : NSNoImage;
        // Push 只在控件中央绘制固定高度的背景，外层圆角裁不到它。
        button.bezelStyle = filled ? NSBezelStyleFlexiblePush : NSBezelStyleRounded;
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 260000
        if (@available(macOS 26, *)) {
            if (style == 1 || style == 2) button.bezelStyle = NSBezelStyleGlass;
            button.tintProminence = filled ? NSTintProminencePrimary : NSTintProminenceAutomatic;
        }
#endif
        if (style != 0) {
            button.wantsLayer = YES;
            button.layer.cornerRadius = MAX(0, [_props[@"radius"] doubleValue]);
            button.layer.masksToBounds = YES;
        } else if (button.layer) {
            button.layer.cornerRadius = 0;
            button.layer.masksToBounds = NO;
        }
        button.bezelColor = filled ? rgba([_props[@"color"] unsignedIntValue]) : nil;
        button.contentTintColor = rgba([_props[filled ? @"foreground" : @"color"] unsignedIntValue]);
    }
}

- (void)send:(NSString *)name data:(id)data {
    if (!_emit) return;
    NSData *json = [NSJSONSerialization dataWithJSONObject:data options:NSJSONWritingFragmentsAllowed error:nil];
    if (json) _emit(name, [[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding]);
}

- (void)activate:(NSControl *)sender {
    if (!sender.enabled) return;
    if (_props[@"state"]) [self open];
    else if ([sender isKindOfClass:NSSwitch.class])
        [self send:@"change" data:(((NSSwitch *)sender).state == NSControlStateValueOn ? @YES : @NO)];
    else if ([sender isKindOfClass:NSSlider.class]) [self send:@"change" data:@(sender.doubleValue)];
    else [self send:@"press" data:NSNull.null];
}

- (void)choose:(NSMenuItem *)sender {
    if (_control.enabled && sender.enabled) [self send:@"change" data:sender.representedObject];
}

static void section(NSMenu *menu, NSString *title) {
    if (menu.numberOfItems && !menu.itemArray.lastObject.isSeparatorItem)
        [menu addItem:NSMenuItem.separatorItem];
    if (!title.length) return;
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 140000
    if (@available(macOS 14, *)) {
        [menu addItem:[NSMenuItem sectionHeaderWithTitle:title]];
        return;
    }
#endif
    [menu addItemWithTitle:title action:nil keyEquivalent:@""].enabled = NO;
}

- (void)fill:(NSMenu *)menu rows:(NSArray *)rows disabled:(BOOL)disabled {
    NSDictionary *state = _props[@"state"];
    menu.autoenablesItems = NO;
    NSString *group = @"";
    BOOL afterGroup = NO;
    for (NSDictionary *row in rows) {
        NSString *title = row[@"label"];
        BOOL enabled = !disabled && ![row[@"disabled"] boolValue];
        NSArray *children = row[@"items"];
        if ([row[@"inline"] boolValue] && children.count) {
            section(menu, title);
            [self fill:menu rows:children disabled:!enabled];
            afterGroup = YES;
            continue;
        }
        NSString *next = row[@"group"] ?: @"";
        if (afterGroup || ![group isEqual:next]) {
            section(menu, [state[@"groupTitles"] boolValue] ? next : @"");
            group = next;
            afterGroup = NO;
        }
        NSMenuItem *item = [menu addItemWithTitle:title action:@selector(choose:) keyEquivalent:@""];
        item.enabled = enabled;
        item.target = self;
        item.representedObject = row[@"id"];
        if ([row[@"swatch"] isKindOfClass:NSNumber.class]) item.image = swatch(row[@"swatch"]);
        else item.image = symbol(row[@"icon"]);
        if ([row[@"checked"] isEqual:@YES] || (![state[@"actionsOnly"] boolValue] &&
                [state[@"value"] isEqual:row[@"id"]])) item.state = NSControlStateValueOn;
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 140400
        if (@available(macOS 14.4, *)) {
            if ([row[@"subtitle"] isKindOfClass:NSString.class]) item.subtitle = row[@"subtitle"];
        }
#endif
        if (enabled && [row[@"destructive"] boolValue]) {
            item.attributedTitle = [[NSAttributedString alloc] initWithString:title
                attributes:@{NSForegroundColorAttributeName: NSColor.systemRedColor}];
        }
        if (children.count) {
            item.action = nil;
            item.submenu = [[NSMenu alloc] initWithTitle:title];
            [self fill:item.submenu rows:children disabled:!enabled];
        }
    }
}

// 先按当前窗口所在屏幕计算空间，再转回锚点坐标，保留 AppKit 的窗口归属和布局方向。
- (NSPoint)location:(NSMenu *)menu {
    NSDictionary *state = _props[@"state"];
    NSRect r = [self.window convertRectToScreen:[self convertRect:self.bounds toView:nil]];
    NSRect screen = self.window.screen.visibleFrame;
    NSSize size = menu.size;
    BOOL rtl = self.userInterfaceLayoutDirection == NSUserInterfaceLayoutDirectionRightToLeft;
    NSString *side = state[@"placement"];
    NSString *align = state[@"align"];
    CGFloat gap = 4;
    CGFloat inset = [state[@"edgeOffset"] isKindOfClass:NSNumber.class] ? [state[@"edgeOffset"] doubleValue] : 0;
    CGFloat factor = [align isEqual:@"center"] ? .5 : ([align isEqual:@"end"] ? 1 : 0);
    CGFloat x, y;
    if ([side isEqual:@"Left"] || [side isEqual:@"Right"]) {
        x = [side isEqual:@"Left"] ? NSMinX(r) - size.width - gap : NSMaxX(r) + gap;
        y = NSMaxY(r) + (size.height - NSHeight(r)) * factor;
    } else {
        r = NSInsetRect(r, MIN(inset, NSWidth(r) / 2), 0);
        x = NSMinX(r) + (NSWidth(r) - size.width) * (rtl ? 1 - factor : factor);
        CGFloat above = NSMaxY(screen) - NSMaxY(r), below = NSMinY(r) - NSMinY(screen);
        BOOL top = [side isEqual:@"Top"];
        if ((top ? above : below) < size.height + gap) top = above > below;
        y = top ? NSMaxY(r) + size.height + gap : NSMinY(r) - gap;
    }
    NSPoint p = NSMakePoint(x + (rtl ? size.width : 0), y);
    return [self convertPoint:[self.window convertPointFromScreen:p] fromView:nil];
}

- (void)open {
    if (_pending || _trackingMenu || !_control.enabled || !self.window || !_props[@"state"]) return;
    _pending = YES;
    // NSMenu 的嵌套事件循环要能继续处理主队列。等挂载命令返回后从 RunLoop 开始跟踪。
    __weak NshAppKitControl *weakSelf = self;
    [NSRunLoop.mainRunLoop performBlock:^{
        NshAppKitControl *host = weakSelf;
        host.pending = NO;
        if (!host.window || !host.emit || !host.control.enabled) return;
        NSDictionary *state = host.props[@"state"];
        NSMenu *menu = [[NSMenu alloc] initWithTitle:state[@"title"] ?: @""];
        [host fill:menu rows:state[@"actions"] ?: state[@"items"] disabled:NO];
        if (!menu.numberOfItems) return;
        host.trackingMenu = menu;
        [host send:@"open" data:@YES];
        [menu popUpMenuPositioningItem:nil atLocation:[host location:menu] inView:host];
        host.trackingMenu = nil;
        [host send:@"open" data:@NO];
    }];
}

- (void)viewWillMoveToWindow:(NSWindow *)window {
    if (window != self.window) [_trackingMenu cancelTracking];
    [super viewWillMoveToWindow:window];
}
@end

NSView *nsh_appkit_create(NSString *kind, NshAppKitEvent emit) NS_RETURNS_RETAINED {
    return [[NshAppKitControl alloc] initWithKind:kind emit:emit];
}
void nsh_appkit_set(NshAppKitControl *view, NSString *name, NSString *json) {
    id value = [NSJSONSerialization JSONObjectWithData:[json dataUsingEncoding:NSUTF8StringEncoding]
                                               options:NSJSONReadingFragmentsAllowed error:nil];
    [view setProp:name value:value == NSNull.null ? nil : value];
}
void nsh_appkit_open(NshAppKitControl *view) { [view open]; }
void nsh_appkit_detach(NshAppKitControl *view) {
    view.emit = nil;
    view.control.target = nil;
    [view.trackingMenu cancelTracking];
}
