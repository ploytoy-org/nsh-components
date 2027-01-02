#import "../native_select/Select.h"
#import "../nav_header.h"

typedef void (*NSHListEmit)(void *, const uint8_t *, size_t);
static BOOL NSHListCanHighlight(NSDictionary *row) {
    return row && ![row[@"disabled"] boolValue] && ![@[@"static",@"choose",@"dropdown",@"input",@"area"] containsObject:row[@"kind"]];
}

@interface NSHListCell : UICollectionViewListCell
@property(nonatomic,strong) UIView *accessoryView;
@end

// 未设置行菜单时，标题和空白处的触摸也直接交给尾部按钮。
@interface NSHListMenuButton : UIButton
@property(nonatomic,weak) NSHListCell *row;
@property(nonatomic,assign) BOOL hasRowMenu;
@property(nonatomic,copy) void (^onOpen)(void);
@end
@implementation NSHListMenuButton
- (BOOL)pointInside:(CGPoint)point withEvent:(UIEvent *)event {
    if (!self.row || self.hasRowMenu) return [super pointInside:point withEvent:event];
    NSHListCell *cell = self.row;
    return cell && CGRectContainsPoint(cell.bounds, [self convertPoint:point toView:cell]);
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willDisplayMenuForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [self.window endEditing:YES];
    [super contextMenuInteraction:interaction willDisplayMenuForConfiguration:configuration animator:animator];
    if (self.onOpen) self.onOpen();
    if (!self.row) self.alpha = 0.6;
    else if (self.row.accessoryView == self) self.row.contentView.alpha = 0.6;
}
- (void)contextMenuInteraction:(UIContextMenuInteraction *)interaction willEndForConfiguration:(UIContextMenuConfiguration *)configuration animator:(id<UIContextMenuInteractionAnimating>)animator {
    [super contextMenuInteraction:interaction willEndForConfiguration:configuration animator:animator];
    if (!self.row) self.alpha = 1;
    else if (self.row.accessoryView == self) self.row.contentView.alpha = 1;
}
@end

@implementation NSHListCell
- (UICollectionViewLayoutAttributes *)preferredLayoutAttributesFittingAttributes:(UICollectionViewLayoutAttributes *)attributes {
    UICollectionViewLayoutAttributes *fit = [super preferredLayoutAttributesFittingAttributes:attributes];
    // 系统列表按正文自适应，另为多行输入配件留出上下各 8 pt。
    if ([self.accessoryView isKindOfClass:UITextView.class]) {
        CGFloat minimum = CGRectGetHeight(self.accessoryView.bounds) + 16;
        fit.size = CGSizeMake(fit.size.width, MAX(fit.size.height, minimum));
    }
    return fit;
}
- (UIView *)hitTest:(CGPoint)point withEvent:(UIEvent *)event {
    UIView *hit = [super hitTest:point withEvent:event];
    if (hit && [self.accessoryView isKindOfClass:NSHListMenuButton.class]) {
        NSHListMenuButton *button = (NSHListMenuButton *)self.accessoryView;
        // 右侧按钮原生处理长按和滑动选取，正文区域仍由列表区分轻点与行菜单。
        if (![button pointInside:[self convertPoint:point toView:button] withEvent:event]) return self;
        return button;
    }
    return hit;
}
@end

@interface NSHListData : UICollectionViewDiffableDataSource<NSString *, NSString *>
@property(nonatomic,copy) NSDictionary *groups;
@property(nonatomic,copy) NSDictionary *rows;
@end
@implementation NSHListData
- (NSDictionary *)groupAtIndex:(NSInteger)index {
    NSString *key = [self sectionIdentifierForIndex:index];
    return key ? self.groups[key] : nil;
}
@end

static UIColor *NSHResolveListColor(id raw, UIColor *tint, UIColor *fallback) {
    if ([raw isKindOfClass:NSString.class]) {
        if ([raw isEqualToString:@"primary"]) return tint ?: UIColor.systemBlueColor;
        if ([raw isEqualToString:@"muted"]) return UIColor.secondaryLabelColor;
    } else if ([raw isKindOfClass:NSNumber.class]) {
        uint32_t rgb = [raw unsignedIntValue] & 0xffffff;
        return [UIColor colorWithRed:((rgb >> 16) & 255) / 255.0
                               green:((rgb >> 8) & 255) / 255.0
                                blue:(rgb & 255) / 255.0
                               alpha:1.0];
    }
    return fallback;
}

static BOOL NSHRowUsesPrimaryTint(NSDictionary *r) {
    if (!r) return NO;
    if ([r[@"button"] isKindOfClass:NSNumber.class]) return YES;
    if ([r[@"kind"] isEqual:@"color"]) return YES;
    if ([r[@"trailing"] isKindOfClass:NSArray.class]) return YES;
    for (NSString *k in @[@"titleColor", @"subtitleColor", @"valueColor", @"chevronColor"]) {
        if ([r[k] isKindOfClass:NSString.class] && [r[k] isEqualToString:@"primary"]) return YES;
    }
    return NO;
}

static NSTextAlignment NSHResolveInputAlignment(id raw) {
    if ([raw isKindOfClass:NSString.class]) {
        if ([raw isEqualToString:@"leading"]) return NSTextAlignmentNatural;
        if ([raw isEqualToString:@"center"]) return NSTextAlignmentCenter;
    }
    return NSTextAlignmentRight;
}

// 取色时只更新配件，保留原行位置和浮窗锚点。
@interface NSHListColorAccessory : UIView
@property(nonatomic,strong) UILabel *label;
@property(nonatomic,strong) UIView *dot;
@end
@implementation NSHListColorAccessory
- (instancetype)init {
    if (!(self = [super initWithFrame:CGRectMake(0, 0, 108, 32)])) return nil;
    self.userInteractionEnabled = NO;
    _dot = [[UIView alloc] initWithFrame:CGRectMake(80, 5, 22, 22)];
    _dot.layer.cornerRadius = 11;
    _dot.layer.borderWidth = 1;
    _label = [[UILabel alloc] initWithFrame:CGRectMake(0, 0, 74, 32)];
    _label.textColor = UIColor.systemBlueColor;
    _label.textAlignment = NSTextAlignmentRight;
    _label.font = [UIFont monospacedSystemFontOfSize:13 weight:UIFontWeightRegular];
    [self addSubview:_label];
    [self addSubview:_dot];
    return self;
}
- (void)update:(NSDictionary *)row tint:(UIColor *)tint {
    unsigned hex = [row[@"swatch"] unsignedIntValue];
    self.label.text = row[@"value"];
    BOOL disabled = [row[@"disabled"] boolValue];
    UIColor *accent = tint ?: UIColor.systemBlueColor;
    self.label.textColor = disabled ? UIColor.tertiaryLabelColor : NSHResolveListColor(row[@"valueColor"], accent, accent);
    self.dot.layer.borderColor = UIColor.separatorColor.CGColor;
    self.dot.backgroundColor = [UIColor colorWithRed:((hex>>16)&255)/255. green:((hex>>8)&255)/255. blue:(hex&255)/255. alpha:1.];
}
@end

static UICellAccessory *NSHTrailingView(UIView *view) {
    UICellAccessoryCustomView *accessory = [[UICellAccessoryCustomView alloc]
        initWithCustomView:view placement:UICellAccessoryPlacementTrailing];
    // 固定视图尺寸不会自动保留布局宽度，尤其是没有 intrinsicContentSize 的色块和文本框。
    accessory.maintainsFixedSize = YES;
    accessory.reservedLayoutWidth = CGRectGetWidth(view.bounds);
    return accessory;
}

// 折叠项仅持有与它配对的原项。宿主重建导航栏时，旧菜单随旧项一起释放。
@interface NSHListCompactItem : UIBarButtonItem
@property(nonatomic,strong) UIBarButtonItem *expandedItem;
@end
@implementation NSHListCompactItem
@end

@interface NSHListController : UIViewController <UICollectionViewDelegate, UICollectionViewDragDelegate, UICollectionViewDropDelegate, UITextViewDelegate, UITextFieldDelegate, UIGestureRecognizerDelegate>
@property(nonatomic,strong) UICollectionView *collectionView;
@property(nonatomic,strong) NSHashTable<UIButton *> *selectTriggers;
@property(nonatomic,weak) UIView *focusedInput;
@property(nonatomic,assign) CGFloat keyboardOverlap;
@property(nonatomic,assign) CGRect keyboardFrame;
@property(nonatomic,assign) CGFloat clearance;
@property(nonatomic,assign) CGFloat topClearance;
@property(nonatomic,assign) BOOL watchScroll;
@property(nonatomic,assign) BOOL searchFocused;
@property(nonatomic,assign) BOOL dismissKeyboardOnTap;
@property(nonatomic,assign) CGFloat lastReportedScrollY;
@property(nonatomic,assign) BOOL hasReportedScrollY;
@property(nonatomic,assign) BOOL cards;
@property(nonatomic,assign) BOOL plain;
@property(nonatomic,assign) BOOL multiSelecting;
@property(nonatomic,assign) BOOL reordering;
@property(nonatomic,assign) BOOL isDraggingReorder;
@property(nonatomic,assign) BOOL handledReorderInDrop;
@property(nonatomic,copy) NSString *draggingKey;
@property(nonatomic,copy) NSString *draggingSection;
@property(nonatomic,assign) BOOL hasCheckedCard;
@property(nonatomic,copy) NSArray<NSNumber *> *itemPadding;
@property(nonatomic,copy) NSDictionary *cardLayout;
@property(nonatomic,strong) NSHListCell *measureCell;
@property(nonatomic,strong) NSHListData *source;
@property(nonatomic,strong) UIImpactFeedbackGenerator *switchFeedback;
@property(nonatomic,strong) UIImpactFeedbackGenerator *reorderFeedback;
@property(nonatomic,copy) NSString *opened;
@property(nonatomic,copy) NSString *tapped;
@property(nonatomic,assign) NSUInteger tapGeneration;
@property(nonatomic,copy) NSString *colorAnchor;
@property(nonatomic,weak) UINavigationController *wheelPanel;
@property(nonatomic,copy) NSString *wheelKey;
@property(nonatomic,assign) NSHListEmit emit;
@property(nonatomic,assign) void *context;
@property(nonatomic,assign) BOOL returning;
@property(nonatomic,assign) BOOL notifyActivation;
@property(nonatomic,assign) BOOL watchTitle;
@property(nonatomic,assign) BOOL notifyTitle;
@property(nonatomic,assign) BOOL reportedTitle;
@property(nonatomic,assign) CGFloat expandedBarHeight;
@property(nonatomic,weak) UILabel *fadingTitle;
@property(nonatomic,copy) NSString *leadingTitle;
@property(nonatomic,assign) BOOL tintHeader;
@property(nonatomic,assign) BOOL collapsed;
@property(nonatomic,strong) UIColor *accentColor;
@property(nonatomic,strong) NSMutableDictionary<NSString *, NSNumber *> *selectionDelta;
@end
static UIBackgroundConfiguration *NSHCardBackground(BOOL active, UIColor *tint) {
    UIBackgroundConfiguration *bg = [UIBackgroundConfiguration listGroupedCellConfiguration];
    bg.cornerRadius = 20;
    if (active) {
        UIColor *accent = tint ?: UIColor.systemBlueColor;
        bg.strokeColor = accent;
        bg.strokeWidth = 1.5;
        bg.backgroundColor = [UIColor colorWithDynamicProvider:^UIColor *(UITraitCollection *tc) {
            UIColor *base = [UIColor.secondarySystemGroupedBackgroundColor resolvedColorWithTraitCollection:tc];
            UIColor *fg = [accent resolvedColorWithTraitCollection:tc];
            CGFloat br = 1, bgc = 1, bb = 1, ba = 1;
            CGFloat fr = 0, fgc = 0, fb = 0, fa = 1;
            [base getRed:&br green:&bgc blue:&bb alpha:&ba];
            [fg getRed:&fr green:&fgc blue:&fb alpha:&fa];
            CGFloat mix = (tc.userInterfaceStyle == UIUserInterfaceStyleDark) ? 0.18 : 0.08;
            return [UIColor colorWithRed:br * (1.0 - mix) + fr * mix
                                   green:bgc * (1.0 - mix) + fgc * mix
                                    blue:bb * (1.0 - mix) + fb * mix
                                   alpha:1.0];
        }];
    }
    return bg;
}

@implementation NSHListController
// 读取未受模态弹窗 tintAdjustmentMode=Dimmed 影响的真实主题主色。
- (UIColor *)resolvedAccentColor {
    return self.accentColor ?: self.collectionView.tintColor ?: UIColor.systemBlueColor;
}
- (void)send:(NSString *)key kind:(NSString *)kind value:(id)value {
    if (!self.emit || !key) return;
    if ([kind isEqual:@"activate"] && !self.notifyActivation) return;
    if ([kind isEqual:@"headerMenu"]) {
        NSDictionary *menu = self.source.groups[key][@"headerMenu"];
        if (![menu isKindOfClass:NSDictionary.class] || [menu[@"disabled"] boolValue] ||
            ![menu[@"items"] containsObject:value]) return;
    } else if (!self.source.rows[key] || [self.source.rows[key][@"disabled"] boolValue]) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[key,kind,value] options:0 error:nil];
    if (data) self.emit(self.context,data.bytes,data.length);
}
- (void)emitReorder:(NSString *)key section:(NSString *)section from:(NSInteger)from to:(NSInteger)to {
    if (!self.emit || !key || !section || from == to || from < 0 || to < 0) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[@"reorder", key, section, @(from), @(to)] options:0 error:nil];
    if (data) self.emit(self.context, data.bytes, data.length);
}
- (BOOL)textFieldShouldReturn:(UITextField *)field {
    [field resignFirstResponder];
    return YES;
}
- (void)textFieldDidBeginEditing:(UITextField *)field { [self focusInput:field]; }
- (void)textViewDidBeginEditing:(UITextView *)view { [self focusInput:view]; }
- (void)textFieldDidEndEditing:(UITextField *)field { if (self.focusedInput == field) [self focusInput:nil]; }
- (void)textViewDidEndEditing:(UITextView *)view { if (self.focusedInput == view) [self focusInput:nil]; }
- (void)focusInput:(UIView *)input {
    self.focusedInput = input;
    [self updateKeyboardAvoidance:YES];
}
- (void)keyboardFrameChanged:(NSNotification *)notification {
    UIWindow *window = self.collectionView.window;
    if (!window || ([notification.object isKindOfClass:UIScreen.class] && notification.object != window.screen)) return;
    NSDictionary *info = notification.userInfo;
    self.keyboardFrame = [notification.name isEqual:UIKeyboardWillHideNotification] ? CGRectZero :
        [info[UIKeyboardFrameEndUserInfoKey] CGRectValue];
    NSTimeInterval duration = [info[UIKeyboardAnimationDurationUserInfoKey] doubleValue];
    UIViewAnimationOptions options = [info[UIKeyboardAnimationCurveUserInfoKey] unsignedIntegerValue] << 16;
    [UIView animateWithDuration:duration delay:0 options:options | UIViewAnimationOptionBeginFromCurrentState animations:^{
        [self updateKeyboardAvoidance:NO];
    } completion:nil];
}
- (void)handleTap:(UITapGestureRecognizer *)tap {
    if (self.dismissKeyboardOnTap) {
        // 向上触达整个窗口，保证点击列表空白区也能收起同页兄弟节点（如顶部 SearchBar）的软键盘。
        [(self.view.window ?: self.collectionView) endEditing:YES];
    }
    NSIndexPath *path = [self.collectionView indexPathForItemAtPoint:[tap locationInView:self.collectionView]];
    if (!path || self.multiSelecting || self.presentedViewController) return;
    UIView *control = [(NSHListCell *)[self.collectionView cellForItemAtIndexPath:path] accessoryView];
    if (![control isKindOfClass:NSHListMenuButton.class]) return;
    NSHListMenuButton *button = (NSHListMenuButton *)control;
    if (!button.hasRowMenu || !button.enabled) return;
    if (@available(iOS 17.4, *)) {
        [button performPrimaryAction];
    } else {
        // 旧系统没有主动展开 UIButton 菜单的公开接口，复用原菜单动作。
        if (button.onOpen) button.onOpen();
        UIAlertController *sheet = [UIAlertController alertControllerWithTitle:button.accessibilityLabel
            message:nil preferredStyle:UIAlertControllerStyleActionSheet];
        for (UIAction *action in button.menu.children) {
            NSString *title = action.state == UIMenuElementStateOn ? [@"✓ " stringByAppendingString:action.title] : action.title;
            [sheet addAction:[UIAlertAction actionWithTitle:title style:UIAlertActionStyleDefault handler:^(__unused UIAlertAction *item) {
                [button sendAction:action];
            }]];
        }
        [sheet addAction:[UIAlertAction actionWithTitle:@"取消" style:UIAlertActionStyleCancel handler:nil]];
        sheet.popoverPresentationController.sourceView = button;
        sheet.popoverPresentationController.sourceRect = button.bounds;
        [self presentViewController:sheet animated:YES completion:nil];
    }
}
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceiveTouch:(UITouch *)touch {
    // 让输入框自己处理光标、文本选择与焦点切换，其他控件保留原来的触摸行为。
    for (UIView *v = touch.view; v && v != self.collectionView; v = v.superview) {
        if ([v isKindOfClass:UITextView.class] || [v isKindOfClass:UIControl.class]) return NO;
    }
    NSIndexPath *path = [self.collectionView indexPathForItemAtPoint:[touch locationInView:self.collectionView]];
    return !path || !NSHListCanHighlight(self.source.rows[[self.source itemIdentifierForIndexPath:path]]);
}
- (void)textViewDidChange:(UITextView *)view {
    if (!view.markedTextRange) [self send:view.accessibilityIdentifier kind:@"input" value:view.text];
}
- (UIMenu *)menu:(NSArray *)items key:(NSString *)key kind:(NSString *)kind {
    NSMutableArray *actions = [NSMutableArray array];
    __weak typeof(self) weak = self;
    NSString *selected = nil;
    if ([kind isEqual:@"choose"]) selected = self.source.rows[key][@"value"];
    if ([kind isEqual:@"headerMenu"]) selected = self.source.groups[key][@"headerMenu"][@"selected"];
    for (NSString *title in items) {
        UIImage *dot = [kind isEqual:@"choose"] ? NSHSelectSwatch(self.source.rows[key][@"swatches"][title]) : nil;
        UIAction *action = [UIAction actionWithTitle:title image:dot identifier:nil handler:^(__unused UIAction *a){
            [weak send:key kind:kind value:title];
        }];
        if ([title isEqual:selected]) action.state = UIMenuElementStateOn;
        [actions addObject:action];
    }
    return [UIMenu menuWithChildren:actions];
}
- (UICollectionReusableView *)supplementary:(NSString *)kind path:(NSIndexPath *)path {
    UICollectionViewListCell *view = [self.collectionView dequeueReusableSupplementaryViewOfKind:kind
        withReuseIdentifier:@"section" forIndexPath:path];
    NSDictionary *group = [self.source groupAtIndex:path.section];
    BOOL header = [kind isEqual:UICollectionElementKindSectionHeader];
    if (self.plain && header) view.backgroundColor = UIColor.systemBackgroundColor;
    UIListContentConfiguration *content = [view defaultContentConfiguration];
    content.text = group[header ? @"title" : @"footer"];
    content.textProperties.numberOfLines = 0;
    view.contentConfiguration = content;
    // 分组标题和尾注也随滚动经过安全区，不能将遮挡范围计入自适应高度。
    view.insetsLayoutMarginsFromSafeArea = NO;
    view.contentView.insetsLayoutMarginsFromSafeArea = NO;
    view.accessories = @[];
    NSDictionary *menu = group[@"headerMenu"];
    if (!header || ![menu isKindOfClass:NSDictionary.class]) return view;

    UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
    config.baseForegroundColor = self.resolvedAccentColor;
    config.attributedTitle = [[NSAttributedString alloc] initWithString:menu[@"title"] attributes:@{
        NSFontAttributeName: [UIFont preferredFontForTextStyle:UIFontTextStyleSubheadline]
    }];
    if ([menu[@"arrow"] boolValue]) config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:
        [UIImageSymbolConfiguration configurationWithTextStyle:UIFontTextStyleCaption2]];
    config.imagePadding = 4;
    config.imagePlacement = NSDirectionalRectEdgeTrailing;
    config.contentInsets = NSDirectionalEdgeInsetsZero;
    config.titleLineBreakMode = NSLineBreakByTruncatingTail;
    NSHListMenuButton *button = [NSHListMenuButton buttonWithType:UIButtonTypeCustom];
    button.configuration = config;
    [self.selectTriggers addObject:button];
    button.showsMenuAsPrimaryAction = YES;
    if (@available(iOS 16.0, *)) button.preferredMenuElementOrder = UIContextMenuConfigurationElementOrderFixed;
    button.enabled = ![menu[@"disabled"] boolValue];
    button.accessibilityValue = menu[@"selected"];
    button.menu = [self menu:menu[@"items"] key:group[@"id"] kind:@"headerMenu"];
    CGFloat maxW = self.collectionView.bounds.size.width * 0.5;
    CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
    button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
    view.accessories = @[NSHTrailingView(button)];
    return view;
}
- (UIContextMenuConfiguration *)collectionView:(UICollectionView *)list contextMenuConfigurationForItemAtIndexPath:(NSIndexPath *)path point:(CGPoint)point {
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *row = self.source.rows[key];
    if (![row[@"menu"] count] || [row[@"disabled"] boolValue] || [row[@"kind"] isEqual:@"select"]) return nil;
    UIView *control = [(NSHListCell *)[list cellForItemAtIndexPath:path] accessoryView];
    if (([control isKindOfClass:UITextField.class] || [control isKindOfClass:UITextView.class] ||
         [control isKindOfClass:UIButton.class]) &&
        CGRectContainsPoint(control.bounds, [list convertPoint:point toView:control])) return nil;
    __weak typeof(self) weak = self;
    return [UIContextMenuConfiguration configurationWithIdentifier:key previewProvider:nil actionProvider:^UIMenu *(__unused NSArray *suggestions) {
        return [weak menu:row[@"menu"] key:key kind:@"menu"];
    }];
}
- (NSHListCell *)cell:(NSString *)key path:(NSIndexPath *)path {
    NSDictionary *r = self.source.rows[key];
    // 搜索框自行绘制背景，独立复用，避免覆盖普通行的系统分组背景。
    NSString *reuse = [r[@"search"] boolValue] ? @"search" : @"row";
    NSHListCell *cell = [self.collectionView dequeueReusableCellWithReuseIdentifier:reuse forIndexPath:path];
    NSString *kind = r[@"kind"];
    BOOL disabled = [r[@"disabled"] boolValue], checked = [r[@"checked"] boolValue];
    cell.contentView.alpha = 1;
    cell.accessibilityIdentifier = key;
    cell.accessibilityTraits = UIAccessibilityTraitNone;
    cell.userInteractionEnabled = !disabled;
    cell.accessoryView = nil;
    NSMutableArray *accessories = [NSMutableArray array];
    UIListContentConfiguration *content = [UIListContentConfiguration subtitleCellConfiguration];
    content.text = r[@"title"];
    content.secondaryText = r[@"subtitle"];
    content.textProperties.numberOfLines = 0;
    content.secondaryTextProperties.numberOfLines = 0;
    UIColor *accent = self.resolvedAccentColor;
    content.textProperties.color = NSHResolveListColor(r[@"titleColor"], accent, UIColor.labelColor);
    content.secondaryTextProperties.color = NSHResolveListColor(r[@"subtitleColor"], accent, UIColor.secondaryLabelColor);
    content.secondaryTextProperties.font = [UIFont preferredFontForTextStyle:UIFontTextStyleFootnote];
    content.textToSecondaryTextVerticalPadding = 3.0;
    if (self.itemPadding.count == 4) {
        content.directionalLayoutMargins = NSDirectionalEdgeInsetsMake(
            [self.itemPadding[0] doubleValue],
            [self.itemPadding[1] doubleValue],
            [self.itemPadding[2] doubleValue],
            [self.itemPadding[3] doubleValue]
        );
    } else if (self.cards) {
        NSDirectionalEdgeInsets margins = content.directionalLayoutMargins;
        margins.top = MAX(margins.top, 14.0);
        margins.bottom = MAX(margins.bottom, 14.0);
        margins.leading = MAX(margins.leading, 16.0);
        margins.trailing = MAX(margins.trailing, 14.0);
        content.directionalLayoutMargins = margins;
    } else if (@available(iOS 26.0, *)) {
        // iOS 26+ 系统默认行高与边距已放宽，直接沿用系统规格。
    } else {
        NSDirectionalEdgeInsets margins = content.directionalLayoutMargins;
        margins.top = MAX(margins.top, 11.0);
        margins.bottom = MAX(margins.bottom, 11.0);
        content.directionalLayoutMargins = margins;
    }
    if ([r[@"glyph"] isKindOfClass:NSArray.class]) {
        NSArray *glyph = r[@"glyph"];
        uint32_t rgb = [glyph[1] unsignedIntValue];
        UIColor *color = [UIColor colorWithRed:(rgb>>16)/255. green:((rgb>>8)&255)/255. blue:(rgb&255)/255. alpha:1];
        NSDictionary *attrs = @{NSFontAttributeName:[UIFont systemFontOfSize:25], NSForegroundColorAttributeName:color};
        CGSize size = [glyph[0] sizeWithAttributes:attrs];
        UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithSize:CGSizeMake(30,30)];
        content.image = [[renderer imageWithActions:^(__unused UIGraphicsImageRendererContext *context) {
            [glyph[0] drawAtPoint:CGPointMake((30-size.width)/2, (30-size.height)/2) withAttributes:attrs];
        }] imageWithRenderingMode:UIImageRenderingModeAlwaysOriginal];
    } else if ([r[@"symbol"] length]) content.image = [UIImage systemImageNamed:r[@"symbol"]];
    __weak typeof(self) weak = self;
    if ([kind isEqual:@"open"]) {
        if (!(self.reordering && [r[@"reorderable"] boolValue] && !disabled)) {
            UICellAccessoryDisclosureIndicator *disclosure = [UICellAccessoryDisclosureIndicator new];
            UIColor *chevronColor = disabled ? UIColor.tertiaryLabelColor
                : NSHResolveListColor(r[@"chevronColor"], accent, nil);
            if (chevronColor) disclosure.tintColor = chevronColor;
            [accessories addObject:disclosure];
        }
    } else if ([kind isEqual:@"select"] && !disabled && [r[@"selectable"] boolValue]) {
        [accessories addObject:[UICellAccessoryMultiselect new]];
    } else if ([kind isEqual:@"switch"]) {
        UISwitch *toggle = [UISwitch new];
        toggle.on = checked;
        toggle.enabled = !disabled;
        toggle.accessibilityLabel = r[@"title"];
        toggle.onTintColor = accent;
        [toggle addAction:[UIAction actionWithHandler:^(UIAction *a) {
            [weak send:key kind:@"switch" value:@([(UISwitch *)a.sender isOn])];
        }] forControlEvents:UIControlEventValueChanged];
        cell.accessoryView = toggle;
    } else if ([kind isEqual:@"choose"] || [kind isEqual:@"dropdown"] || [kind isEqual:@"wheel"]) {
        UIButtonConfiguration *config = [UIButtonConfiguration plainButtonConfiguration];
        config.attributedTitle = NSHSelectTitle(r[@"value"], r[@"swatches"][r[@"value"]]);
        config.baseForegroundColor = accent;
        config.contentInsets = NSDirectionalEdgeInsetsMake(0, 8, 0, 0);
        UIImageSymbolConfiguration *sym = [UIImageSymbolConfiguration configurationWithPointSize:12 weight:UIImageSymbolWeightMedium scale:UIImageSymbolScaleSmall];
        config.image = [UIImage systemImageNamed:@"chevron.up.chevron.down" withConfiguration:sym];
        config.imagePlacement = NSDirectionalRectEdgeTrailing;
        config.imagePadding = 5;
        config.titleLineBreakMode = NSLineBreakByTruncatingTail;
        UIButton *button;
        if ([kind isEqual:@"wheel"]) {
            button = [UIButton buttonWithConfiguration:config primaryAction:nil];
            [button addAction:[UIAction actionWithHandler:^(__unused UIAction *a) {
                [weak showWheel:key];
            }] forControlEvents:UIControlEventTouchUpInside];
            [button addGestureRecognizer:[[UILongPressGestureRecognizer alloc] initWithTarget:self action:@selector(holdWheel:)]];
            button.accessibilityIdentifier = key;
        } else {
            NSHListMenuButton *trigger = [NSHListMenuButton buttonWithType:UIButtonTypeCustom];
            trigger.configuration = config;
            trigger.row = cell;
            trigger.onOpen = ^{ [weak send:key kind:@"activate" value:@YES]; };
            trigger.hasRowMenu = [r[@"menu"] count] > 0;
            trigger.menu = [self menu:r[@"options"] key:key kind:kind];
            if (@available(iOS 16.0, *)) trigger.preferredMenuElementOrder = UIContextMenuConfigurationElementOrderFixed;
            trigger.showsMenuAsPrimaryAction = YES;
            button = trigger;
        }
        [self.selectTriggers addObject:button];
        button.enabled = !disabled && [r[@"options"] count] > 0;
        button.accessibilityLabel = r[@"title"];
        button.accessibilityValue = r[@"value"];
        CGFloat maxW = self.collectionView.bounds.size.width > 0 ? self.collectionView.bounds.size.width * 0.5 : 180;
        CGSize fit = [button sizeThatFits:CGSizeMake(maxW, 44)];
        button.bounds = CGRectMake(0, 0, MIN(fit.width, maxW), 44);
        cell.accessoryView = button;
    } else if ([kind isEqual:@"color"]) {
        NSHListColorAccessory *color = [NSHListColorAccessory new];
        [color update:r tint:accent];
        cell.accessoryView = color;
    } else if ([kind isEqual:@"input"] || [kind isEqual:@"area"]) {
        CGFloat listWidth = self.collectionView.bounds.size.width > 0 ? self.collectionView.bounds.size.width : 360.0;
        CGFloat inputWidth = MAX(120.0, MIN(220.0, listWidth * 0.45));
        CGRect frame = CGRectMake(0, 0, inputWidth, 38);
        if ([kind isEqual:@"input"]) {
            BOOL search = [r[@"search"] boolValue];
            UITextField *field;
            if (search) {
                content.text = nil;
                frame.size.width = MAX(100, listWidth - 64);
                field = [[UISearchTextField alloc] initWithFrame:frame];
                field.backgroundColor = UIColor.clearColor;
                field.placeholder = r[@"title"];
                field.autocapitalizationType = UITextAutocapitalizationTypeNone;
                field.autocorrectionType = UITextAutocorrectionTypeNo;
                field.textAlignment = NSTextAlignmentNatural;
            } else {
                field = [[UITextField alloc] initWithFrame:frame];
                field.textAlignment = NSHResolveInputAlignment(r[@"inputAlign"]);
            }
            field.delegate = self;
            field.accessibilityIdentifier = key;
            field.returnKeyType = search ? UIReturnKeySearch : UIReturnKeyDone;
            field.text = r[@"value"];
            field.clearButtonMode = UITextFieldViewModeWhileEditing;
            field.accessibilityLabel = r[@"title"];
            [field addAction:[UIAction actionWithHandler:^(UIAction *a){
                UITextField *sender = a.sender;
                if (!sender.markedTextRange) [weak send:key kind:@"input" value:sender.text ?: @""];
            }] forControlEvents:UIControlEventEditingChanged];
            cell.accessoryView = field;
        } else {
            frame.size.height = 94;
            UITextView *area = [[UITextView alloc] initWithFrame:frame];
            area.backgroundColor = UIColor.clearColor;
            area.font = [UIFont preferredFontForTextStyle:UIFontTextStyleBody];
            area.adjustsFontForContentSizeCategory = YES;
            area.textAlignment = NSHResolveInputAlignment(r[@"inputAlign"]);
            area.accessibilityIdentifier = key;
            area.accessibilityLabel = r[@"title"];
            area.text = r[@"value"];
            area.delegate = self;
            cell.accessoryView = area;
        }
    } else if ([kind isEqual:@"press"] && [r[@"trailing"] isKindOfClass:NSArray.class]) {
        NSArray *trailing = r[@"trailing"];
        NSHListMenuButton *more = [NSHListMenuButton buttonWithType:UIButtonTypeSystem];
        more.onOpen = ^{ [weak send:key kind:@"activate" value:@YES]; };
        [more setTitle:trailing[0] forState:UIControlStateNormal];
        more.titleLabel.font = [UIFont systemFontOfSize:22];
        more.tintColor = accent;
        more.accessibilityLabel = @"更多操作";
        more.bounds = CGRectMake(0,0,44,44);
        more.enabled = !disabled && [trailing[1] count] > 0;
        more.menu = [self menu:trailing[1] key:key kind:@"dropdown"];
        if (@available(iOS 16.0, *)) more.preferredMenuElementOrder = UIContextMenuConfigurationElementOrderFixed;
        more.showsMenuAsPrimaryAction = YES;
        cell.accessoryView = more;
    } else if (checked && [kind isEqual:@"press"]) {
        [accessories addObject:[UICellAccessoryCheckmark new]];
    }
    if ([r[@"value"] length] && !cell.accessoryView) {
        UILabel *label = [UILabel new];
        label.text = r[@"value"];
        label.textColor = disabled ? UIColor.tertiaryLabelColor
            : NSHResolveListColor(r[@"valueColor"], accent, UIColor.secondaryLabelColor);
        [label sizeToFit];
        cell.accessoryView = label;
    }
    if (cell.accessoryView) [accessories addObject:NSHTrailingView(cell.accessoryView)];
    if (self.reordering && [r[@"reorderable"] boolValue] && !disabled) {
        UICellAccessoryReorder *reorder = [[UICellAccessoryReorder alloc] init];
        reorder.displayedState = UICellAccessoryDisplayedAlways;
        [accessories addObject:reorder];
    }
    cell.accessories = accessories;
    if ([r[@"button"] isKindOfClass:NSNumber.class]) {
        content.textProperties.color = accent;
        content.textProperties.alignment = [r[@"button"] boolValue] ? UIListContentTextAlignmentCenter : UIListContentTextAlignmentNatural;
        cell.accessibilityTraits |= UIAccessibilityTraitButton;
    }
    if (disabled) content.textProperties.color = content.secondaryTextProperties.color = UIColor.tertiaryLabelColor;
    if ([r[@"search"] boolValue]) {
        cell.backgroundConfiguration = UIBackgroundConfiguration.clearConfiguration;
    } else if (self.cards) {
        BOOL active = !self.multiSelecting && checked && [kind isEqual:@"press"];
        cell.backgroundConfiguration = NSHCardBackground(active, accent);
        content.textProperties.font = [UIFont preferredFontForTextStyle:UIFontTextStyleHeadline];
        content.textProperties.numberOfLines = 2;
        content.secondaryTextProperties.numberOfLines = 2;
    } else {
        if (@available(iOS 16.0, *)) {
            cell.backgroundConfiguration = [cell defaultBackgroundConfiguration];
        } else {
            cell.backgroundConfiguration = self.plain
                ? [UIBackgroundConfiguration listPlainCellConfiguration]
                : [UIBackgroundConfiguration listGroupedCellConfiguration];
        }
    }
    cell.contentConfiguration = content;
    // 滚动容器已处理安全区。行跨过导航栏或底部时，不能把遮挡高度再计入自适应行高，
    // 否则同一行会随偏移不断改变尺寸，触发 UICollectionView 递归布局。
    cell.insetsLayoutMarginsFromSafeArea = NO;
    cell.contentView.insetsLayoutMarginsFromSafeArea = NO;
    return cell;
}
- (CGFloat)measureCardHeight:(NSDictionary *)r width:(CGFloat)colWidth {
    if (!self.measureCell) {
        self.measureCell = [[NSHListCell alloc] initWithFrame:CGRectMake(0, 0, colWidth, 128)];
    }
    NSHListCell *cell = self.measureCell;
    NSString *kind = r[@"kind"];
    BOOL disabled = [r[@"disabled"] boolValue], checked = [r[@"checked"] boolValue];
    UIListContentConfiguration *content = [UIListContentConfiguration subtitleCellConfiguration];
    content.text = r[@"title"];
    content.secondaryText = r[@"subtitle"];
    content.textProperties.font = [UIFont preferredFontForTextStyle:UIFontTextStyleHeadline];
    content.textProperties.numberOfLines = 2;
    content.secondaryTextProperties.numberOfLines = 2;
    content.secondaryTextProperties.font = [UIFont preferredFontForTextStyle:UIFontTextStyleFootnote];
    content.textToSecondaryTextVerticalPadding = 3.0;
    if (self.itemPadding.count == 4) {
        content.directionalLayoutMargins = NSDirectionalEdgeInsetsMake(
            [self.itemPadding[0] doubleValue],
            [self.itemPadding[1] doubleValue],
            [self.itemPadding[2] doubleValue],
            [self.itemPadding[3] doubleValue]
        );
    } else {
        NSDirectionalEdgeInsets margins = content.directionalLayoutMargins;
        margins.top = MAX(margins.top, 14.0);
        margins.bottom = MAX(margins.bottom, 14.0);
        margins.leading = MAX(margins.leading, 16.0);
        margins.trailing = MAX(margins.trailing, 14.0);
        content.directionalLayoutMargins = margins;
    }
    if ([r[@"glyph"] isKindOfClass:NSArray.class]) {
        UIGraphicsImageRenderer *renderer = [[UIGraphicsImageRenderer alloc] initWithSize:CGSizeMake(30, 30)];
        content.image = [renderer imageWithActions:^(__unused UIGraphicsImageRendererContext *context) {}];
    } else if ([r[@"symbol"] length]) {
        content.image = [UIImage systemImageNamed:r[@"symbol"]];
    }
    NSMutableArray *accessories = [NSMutableArray array];
    if ([kind isEqual:@"open"]) {
        UICellAccessoryDisclosureIndicator *disclosure = [UICellAccessoryDisclosureIndicator new];
        UIColor *chevronColor = disabled ? UIColor.tertiaryLabelColor
            : NSHResolveListColor(r[@"chevronColor"], self.resolvedAccentColor, nil);
        if (chevronColor) disclosure.tintColor = chevronColor;
        [accessories addObject:disclosure];
    } else if ([kind isEqual:@"select"] && !disabled && [r[@"selectable"] boolValue]) {
        [accessories addObject:[UICellAccessoryMultiselect new]];
    } else if (checked && [kind isEqual:@"press"]) {
        [accessories addObject:[UICellAccessoryCheckmark new]];
    }
    cell.accessories = accessories;
    cell.contentConfiguration = content;
    cell.insetsLayoutMarginsFromSafeArea = NO;
    cell.contentView.insetsLayoutMarginsFromSafeArea = NO;
    cell.bounds = CGRectMake(0, 0, colWidth, 128);
    [cell setNeedsLayout];
    [cell layoutIfNeeded];
    CGSize target = CGSizeMake(colWidth, UILayoutFittingCompressedSize.height);
    CGSize fit = [cell systemLayoutSizeFittingSize:target
                     withHorizontalFittingPriority:UILayoutPriorityRequired
                           verticalFittingPriority:UILayoutPriorityFittingSizeLevel];
    return MAX(ceil(fit.height), 64.0);
}
- (UICollectionViewCompositionalLayout *)buildLayout {
    __weak typeof(self) weak = self;
    return [[UICollectionViewCompositionalLayout alloc]
        initWithSectionProvider:^NSCollectionLayoutSection *(NSInteger index, id<NSCollectionLayoutEnvironment> environment) {
            NSDictionary *group = [weak.source groupAtIndex:index];
            if (weak.cards) {
                NSDictionary *cfg = [weak.cardLayout isKindOfClass:NSDictionary.class] ? weak.cardLayout : nil;
                CGFloat minW = cfg[@"minWidth"] ? MAX(1.0, [cfg[@"minWidth"] doubleValue]) : 164.0;
                NSInteger maxCols = cfg[@"maxColumns"] ? MAX(1, [cfg[@"maxColumns"] integerValue]) : 4;
                CGFloat spacing = cfg[@"spacing"] ? MAX(0.0, [cfg[@"spacing"] doubleValue]) : 12.0;
                NSString *heightMode = [cfg[@"height"] isKindOfClass:NSString.class] ? cfg[@"height"] : @"equalRow";

                CGFloat width = environment.container.effectiveContentSize.width;
                CGFloat avail = MAX(1.0, width - 32.0 + spacing);
                CGFloat step = MAX(1.0, minW + spacing);
                NSInteger columns = UIContentSizeCategoryIsAccessibilityCategory(environment.traitCollection.preferredContentSizeCategory)
                    ? 1
                    : MAX(1, MIN(maxCols, (NSInteger)floor(avail / step)));
                CGFloat colWidth = MAX(44.0, (width - 32.0 - (columns - 1) * spacing) / columns);
                NSCollectionLayoutDimension *full = [NSCollectionLayoutDimension fractionalWidthDimension:1];

                NSCollectionLayoutSection *cards = nil;
                NSArray *sectionRows = [group[@"rows"] isKindOfClass:NSArray.class] ? group[@"rows"] : @[];
                if ([heightMode isEqual:@"intrinsic"] || sectionRows.count == 0) {
                    NSCollectionLayoutSize *size = [NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension estimatedDimension:128]];
                    NSCollectionLayoutItem *item = [NSCollectionLayoutItem itemWithLayoutSize:size];
                    NSCollectionLayoutGroup *line = [NSCollectionLayoutGroup horizontalGroupWithLayoutSize:size subitem:item count:columns];
                    line.interItemSpacing = [NSCollectionLayoutSpacing fixedSpacing:spacing];
                    cards = [NSCollectionLayoutSection sectionWithGroup:line];
                    cards.interGroupSpacing = spacing;
                } else if ([heightMode isEqual:@"uniform"]) {
                    CGFloat maxH = 64.0;
                    for (NSDictionary *r in weak.source.rows.allValues) {
                        maxH = MAX(maxH, [weak measureCardHeight:r width:colWidth]);
                    }
                    NSCollectionLayoutItem *item = [NSCollectionLayoutItem itemWithLayoutSize:[NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension fractionalHeightDimension:1.0]]];
                    NSCollectionLayoutGroup *line = [NSCollectionLayoutGroup horizontalGroupWithLayoutSize:[NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension absoluteDimension:maxH]] subitem:item count:columns];
                    line.interItemSpacing = [NSCollectionLayoutSpacing fixedSpacing:spacing];
                    cards = [NSCollectionLayoutSection sectionWithGroup:line];
                    cards.interGroupSpacing = spacing;
                } else {
                    NSMutableArray<NSCollectionLayoutItem *> *rowGroups = [NSMutableArray array];
                    CGFloat totalH = 0;
                    for (NSUInteger i = 0; i < sectionRows.count; i += (NSUInteger)columns) {
                        CGFloat rowH = 64.0;
                        NSUInteger end = MIN(sectionRows.count, i + (NSUInteger)columns);
                        for (NSUInteger j = i; j < end; j++) {
                            NSDictionary *r = sectionRows[j];
                            NSDictionary *live = weak.source.rows[r[@"id"]] ?: r;
                            rowH = MAX(rowH, [weak measureCardHeight:live width:colWidth]);
                        }
                        NSCollectionLayoutItem *item = [NSCollectionLayoutItem itemWithLayoutSize:[NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension fractionalHeightDimension:1.0]]];
                        NSCollectionLayoutGroup *line = [NSCollectionLayoutGroup horizontalGroupWithLayoutSize:[NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension absoluteDimension:rowH]] subitem:item count:columns];
                        line.interItemSpacing = [NSCollectionLayoutSpacing fixedSpacing:spacing];
                        [rowGroups addObject:line];
                        totalH += rowH;
                    }
                    if (rowGroups.count > 1) totalH += (rowGroups.count - 1) * spacing;
                    NSCollectionLayoutGroup *secGroup = [NSCollectionLayoutGroup verticalGroupWithLayoutSize:[NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension absoluteDimension:MAX(totalH, 1.0)]] subitems:rowGroups];
                    secGroup.interItemSpacing = [NSCollectionLayoutSpacing fixedSpacing:spacing];
                    cards = [NSCollectionLayoutSection sectionWithGroup:secGroup];
                }
                cards.contentInsets = NSDirectionalEdgeInsetsMake(12, 16, 12, 16);
                if ([group[@"title"] length]) {
                    NSCollectionLayoutSize *header = [NSCollectionLayoutSize sizeWithWidthDimension:full heightDimension:[NSCollectionLayoutDimension estimatedDimension:40]];
                    cards.boundarySupplementaryItems = @[[NSCollectionLayoutBoundarySupplementaryItem boundarySupplementaryItemWithLayoutSize:header elementKind:UICollectionElementKindSectionHeader alignment:NSRectAlignmentTop]];
                }
                return cards;
            }
            UICollectionLayoutListConfiguration *config = [[UICollectionLayoutListConfiguration alloc]
                initWithAppearance:weak.plain ? UICollectionLayoutListAppearancePlain : UICollectionLayoutListAppearanceInsetGrouped];
            if ([group[@"title"] length] || [group[@"headerMenu"] isKindOfClass:NSDictionary.class])
                config.headerMode = UICollectionLayoutListHeaderModeSupplementary;
            if ([group[@"footer"] length]) config.footerMode = UICollectionLayoutListFooterModeSupplementary;
            NSCollectionLayoutSection *section = [NSCollectionLayoutSection sectionWithListConfiguration:config layoutEnvironment:environment];
            // 通栏普通模式保留标题吸顶（尾注不吸顶）；排序模式关闭通栏标题吸顶，
            // 避免 UIKit 在底部过拉拖拽排序时将吸顶 SectionHeader 错误跳位至列表中部/底部。
            if (weak.plain && section.boundarySupplementaryItems.count > 0) {
                NSArray *items = section.boundarySupplementaryItems;
                for (NSCollectionLayoutBoundarySupplementaryItem *item in items) {
                    if ([item.elementKind isEqual:UICollectionElementKindSectionFooter]) {
                        item.pinToVisibleBounds = NO;
                    } else if (weak.reordering && [item.elementKind isEqual:UICollectionElementKindSectionHeader]) {
                        item.pinToVisibleBounds = NO;
                    }
                }
                section.boundarySupplementaryItems = items;
            }
            return section;
        }];
}
- (void)loadView {
    self.collectionView = [[UICollectionView alloc] initWithFrame:CGRectZero collectionViewLayout:[self buildLayout]];
    self.view = self.collectionView;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    self.selectTriggers = [NSHashTable weakObjectsHashTable];
    self.collectionView.delegate = self;
    self.collectionView.dragDelegate = self;
    self.collectionView.dropDelegate = self;
    self.collectionView.dragInteractionEnabled = NO;
    // 使用 Fast 节奏避免不等高行（如带副标题与不带副标题混排）在边界处发生 0ms 乒乓换位与连续震动。
    self.collectionView.reorderingCadence = UICollectionViewReorderingCadenceFast;
    self.collectionView.backgroundColor = self.plain ? UIColor.systemBackgroundColor : UIColor.systemGroupedBackgroundColor;
    self.collectionView.alwaysBounceVertical = YES;
    self.collectionView.allowsSelectionDuringEditing = YES;
    self.collectionView.allowsMultipleSelectionDuringEditing = NO;
    [self.collectionView registerClass:NSHListCell.class forCellWithReuseIdentifier:@"row"];
    [self.collectionView registerClass:NSHListCell.class forCellWithReuseIdentifier:@"search"];
    for (NSString *kind in @[UICollectionElementKindSectionHeader, UICollectionElementKindSectionFooter]) {
        [self.collectionView registerClass:UICollectionViewListCell.class forSupplementaryViewOfKind:kind withReuseIdentifier:@"section"];
    }
    UITapGestureRecognizer *tap = [[UITapGestureRecognizer alloc] initWithTarget:self action:@selector(handleTap:)];
    tap.delegate = self;
    tap.cancelsTouchesInView = NO;
    [self.collectionView addGestureRecognizer:tap];
    self.collectionView.keyboardDismissMode = UIScrollViewKeyboardDismissModeInteractive;
    self.dismissKeyboardOnTap = YES;
    for (NSNotificationName name in @[UIKeyboardWillChangeFrameNotification, UIKeyboardWillHideNotification]) {
        [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(keyboardFrameChanged:) name:name object:nil];
    }
    __weak typeof(self) weak = self;
    self.source = [[NSHListData alloc] initWithCollectionView:self.collectionView
        cellProvider:^UICollectionViewCell *(__unused UICollectionView *list, NSIndexPath *path, NSString *key) {
            return [weak cell:key path:path];
        }];
    self.source.supplementaryViewProvider = ^UICollectionReusableView *(__unused UICollectionView *list, NSString *kind, NSIndexPath *path) {
        return [weak supplementary:kind path:path];
    };
    self.source.reorderingHandlers.canReorderItemHandler = ^BOOL(NSString *item) {
        if (!weak.reordering) return NO;
        NSDictionary *row = weak.source.rows[item];
        return [row[@"reorderable"] boolValue] && ![row[@"disabled"] boolValue];
    };
    self.source.reorderingHandlers.didReorderHandler = ^(NSDiffableDataSourceTransaction<NSString *, NSString *> *transaction) {
        if (weak.handledReorderInDrop || !weak.reordering) return;
        NSDiffableDataSourceSnapshot<NSString *, NSString *> *before = transaction.initialSnapshot;
        NSDiffableDataSourceSnapshot<NSString *, NSString *> *after = transaction.finalSnapshot;
        for (NSString *sec in after.sectionIdentifiers) {
            NSArray<NSString *> *oldItems = [before itemIdentifiersInSectionWithIdentifier:sec];
            NSArray<NSString *> *newItems = [after itemIdentifiersInSectionWithIdentifier:sec];
            if (oldItems.count != newItems.count || [oldItems isEqualToArray:newItems]) continue;
            NSString *movedKey = nil;
            NSInteger bestFrom = 0, bestTo = 0, bestDist = 0;
            for (NSInteger newIdx = 0; newIdx < (NSInteger)newItems.count; newIdx++) {
                NSString *k = newItems[newIdx];
                NSInteger oldIdx = [oldItems indexOfObject:k];
                if (oldIdx == NSNotFound) continue;
                NSInteger dist = labs(newIdx - oldIdx);
                if (dist > bestDist) {
                    bestDist = dist;
                    movedKey = k;
                    bestFrom = oldIdx;
                    bestTo = newIdx;
                }
            }
            if (movedKey && bestFrom != bestTo) {
                [weak emitReorder:movedKey section:sec from:bestFrom to:bestTo];
            }
        }
    };
}

- (NSIndexPath *)collectionView:(UICollectionView *)collectionView
targetIndexPathForMoveOfItemFromOriginalIndexPath:(NSIndexPath *)originalIndexPath
             atCurrentIndexPath:(NSIndexPath *)currentIndexPath
            toProposedIndexPath:(NSIndexPath *)proposedIndexPath {
    if (!self.reordering || proposedIndexPath.section != originalIndexPath.section) {
        return currentIndexPath;
    }
    NSString *key = [self.source itemIdentifierForIndexPath:proposedIndexPath];
    NSDictionary *row = key ? self.source.rows[key] : nil;
    if (!row || ![row[@"reorderable"] boolValue] || [row[@"disabled"] boolValue]) {
        return currentIndexPath;
    }
    return proposedIndexPath;
}

- (NSArray<UIDragItem *> *)collectionView:(UICollectionView *)collectionView
             itemsForBeginningDragSession:(id<UIDragSession>)session
                              atIndexPath:(NSIndexPath *)indexPath {
    if (!self.reordering || collectionView.hasActiveDrop) return @[];
    NSString *key = [self.source itemIdentifierForIndexPath:indexPath];
    NSDictionary *row = key ? self.source.rows[key] : nil;
    if (!key || ![row[@"reorderable"] boolValue] || [row[@"disabled"] boolValue]) return @[];
    UICollectionViewCell *cell = [collectionView cellForItemAtIndexPath:indexPath];
    if (cell) {
        [cell.layer removeAllAnimations];
        cell.alpha = 1.0;
        cell.contentView.alpha = 1.0;
        for (UIView *sub in cell.contentView.subviews) {
            sub.alpha = 1.0;
        }
        [cell layoutIfNeeded];
    }
    self.draggingKey = key;
    self.draggingSection = [self.source sectionIdentifierForIndex:indexPath.section];
    NSItemProvider *provider = [[NSItemProvider alloc] initWithObject:key];
    UIDragItem *item = [[UIDragItem alloc] initWithItemProvider:provider];
    item.localObject = key;
    return @[item];
}

- (UIDragPreviewParameters *)collectionView:(UICollectionView *)collectionView
      dragPreviewParametersForItemAtIndexPath:(NSIndexPath *)indexPath {
    UICollectionViewCell *cell = [collectionView cellForItemAtIndexPath:indexPath];
    if (!cell) return nil;
    // 确保内容配置在 UIKit 截取拖拽预览前完成布局且不透明度已恢复为 1.0，避免刚落位再拎起截出淡白卡。
    [cell.layer removeAllAnimations];
    cell.alpha = 1.0;
    cell.contentView.alpha = 1.0;
    for (UIView *sub in cell.contentView.subviews) {
        sub.alpha = 1.0;
    }
    [cell layoutIfNeeded];
    UIDragPreviewParameters *params = [[UIDragPreviewParameters alloc] init];
    params.backgroundColor = self.plain ? UIColor.systemBackgroundColor : UIColor.secondarySystemGroupedBackgroundColor;
    CGFloat radius = self.cards ? 20.0 : (self.plain ? 12.0 : 16.0);
    params.visiblePath = [UIBezierPath bezierPathWithRoundedRect:cell.bounds cornerRadius:radius];
    return params;
}

- (void)collectionView:(UICollectionView *)collectionView
    dragSessionWillBegin:(id<UIDragSession>)session {
    self.isDraggingReorder = YES;
    self.handledReorderInDrop = NO;
}

- (void)collectionView:(UICollectionView *)collectionView
     dragSessionDidEnd:(id<UIDragSession>)session {
    self.isDraggingReorder = NO;
    self.handledReorderInDrop = NO;
    self.draggingKey = nil;
    self.draggingSection = nil;
}

- (BOOL)collectionView:(UICollectionView *)collectionView
    canHandleDropSession:(id<UIDropSession>)session {
    return self.reordering && session.localDragSession != nil;
}

- (UICollectionViewDropProposal *)collectionView:(UICollectionView *)collectionView
                            dropSessionDidUpdate:(id<UIDropSession>)session
                        withDestinationIndexPath:(NSIndexPath *)destinationIndexPath {
    if (!self.reordering || session.localDragSession == nil) {
        return [[UICollectionViewDropProposal alloc] initWithDropOperation:UIDropOperationCancel];
    }
    if (!destinationIndexPath) {
        return [[UICollectionViewDropProposal alloc] initWithDropOperation:UIDropOperationMove
                                                                    intent:UICollectionViewDropIntentUnspecified];
    }
    NSString *destSec = [self.source sectionIdentifierForIndex:destinationIndexPath.section];
    if (!destSec || ![destSec isEqualToString:self.draggingSection]) {
        return [[UICollectionViewDropProposal alloc] initWithDropOperation:UIDropOperationForbidden];
    }
    NSString *destKey = [self.source itemIdentifierForIndexPath:destinationIndexPath];
    NSDictionary *destRow = destKey ? self.source.rows[destKey] : nil;
    if (destRow && (![destRow[@"reorderable"] boolValue] || [destRow[@"disabled"] boolValue])) {
        return [[UICollectionViewDropProposal alloc] initWithDropOperation:UIDropOperationForbidden];
    }
    return [[UICollectionViewDropProposal alloc] initWithDropOperation:UIDropOperationMove
                                                                intent:UICollectionViewDropIntentInsertAtDestinationIndexPath];
}

- (void)collectionView:(UICollectionView *)collectionView
    performDropWithCoordinator:(id<UICollectionViewDropCoordinator>)coordinator {
    id<UICollectionViewDropItem> dropItem = coordinator.items.firstObject;
    if (!dropItem) return;
    NSString *key = [dropItem.dragItem.localObject isKindOfClass:NSString.class]
        ? (NSString *)dropItem.dragItem.localObject
        : self.draggingKey;
    NSIndexPath *sourcePath = dropItem.sourceIndexPath ?: (key ? [self.source indexPathForItemIdentifier:key] : nil);
    NSIndexPath *destPath = coordinator.destinationIndexPath;
    if (!key || !sourcePath || !destPath || sourcePath.section != destPath.section) return;
    NSString *sectionId = [self.source sectionIdentifierForIndex:sourcePath.section];
    if (!sectionId) return;
    NSArray<NSString *> *items = [self.source.snapshot itemIdentifiersInSectionWithIdentifier:sectionId];
    if (items.count == 0) return;
    NSInteger targetIdx = MIN(MAX(0, destPath.item), (NSInteger)items.count - 1);
    NSString *targetKey = items[targetIdx];
    NSDictionary *targetRow = self.source.rows[targetKey];
    if (![targetRow[@"reorderable"] boolValue] || [targetRow[@"disabled"] boolValue]) return;
    if (sourcePath.item != targetIdx) {
        NSDiffableDataSourceSnapshot<NSString *, NSString *> *snap = self.source.snapshot;
        if (targetIdx < sourcePath.item) {
            [snap moveItemWithIdentifier:key beforeItemWithIdentifier:targetKey];
        } else {
            [snap moveItemWithIdentifier:key afterItemWithIdentifier:targetKey];
        }
        self.handledReorderInDrop = YES;
        // Drop 动画交由 dropCoordinator 独占执行，避免与 DiffableDataSource 淡入动画叠冲突导致原 cell 滞留半透明。
        [self.source applySnapshot:snap animatingDifferences:NO];
        [self emitReorder:key section:sectionId from:sourcePath.item to:targetIdx];
    }
    NSIndexPath *finalPath = [NSIndexPath indexPathForItem:targetIdx inSection:sourcePath.section];
    [coordinator dropItem:dropItem.dragItem toItemAtIndexPath:finalPath];
}
- (void)restore {
    if (self.returning || (self.selectionDelta && self.multiSelecting)) return;
    if (self.multiSelecting) {
        // 仅校正受控状态的差异，避免反复设置选中打断系统连续拖选。
        NSSet *selected = [NSSet setWithArray:self.collectionView.indexPathsForSelectedItems ?: @[]];
        for (NSIndexPath *path in selected) {
            NSDictionary *row = self.source.rows[[self.source itemIdentifierForIndexPath:path]];
            if (![row[@"checked"] boolValue] || [row[@"disabled"] boolValue] || ![row[@"selectable"] boolValue])
                [self.collectionView deselectItemAtIndexPath:path animated:NO];
        }
        for (NSString *key in self.source.rows) {
            NSDictionary *row = self.source.rows[key];
            if (![row[@"checked"] boolValue] || [row[@"disabled"] boolValue] || ![row[@"selectable"] boolValue]) continue;
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (path && ![selected containsObject:path])
                [self.collectionView selectItemAtIndexPath:path animated:NO scrollPosition:UICollectionViewScrollPositionNone];
        }
        return;
    }
    NSIndexPath *target = self.opened ? [self.source indexPathForItemIdentifier:self.opened] : nil;
    NSArray *selected = self.collectionView.indexPathsForSelectedItems;
    for (NSIndexPath *path in selected) {
        if (!target && [self.tapped isEqual:[self.source itemIdentifierForIndexPath:path]]) continue;
        if (![path isEqual:target]) [self.collectionView deselectItemAtIndexPath:path animated:YES];
    }
    if (target && ![selected containsObject:target])
        [self.collectionView selectItemAtIndexPath:target animated:NO scrollPosition:UICollectionViewScrollPositionNone];
}
- (void)syncScrollInsets {
    UICollectionView *list = self.collectionView;
    if (!self.multiSelecting && list.contentInsetAdjustmentBehavior == UIScrollViewContentInsetAdjustmentNever) {
        BOOL atTop = !list.isDragging && !list.isDecelerating && list.contentOffset.y <= -list.adjustedContentInset.top + 0.5;
        list.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentAutomatic;
        if (atTop) list.contentOffset = CGPointMake(list.contentOffset.x, -list.adjustedContentInset.top);
    }
    UIEdgeInsets target = UIEdgeInsetsZero;
    UIEdgeInsets current = list.contentInset;
    // NSH 编辑态小标题页面使用 Never，稳定保留显式顶部避让。切换大标题时交回 UIKit 自动计算。
    // 若每次刷新选中数都切换回 Automatic，顶部偏移会反复跳动，打断 UIKit 连续选择。
    if (list.contentInsetAdjustmentBehavior == UIScrollViewContentInsetAdjustmentNever)
        target.top = list.safeAreaInsets.top;
    target.top += self.topClearance;
    // 自动调整时 UIKit 已经预留了底部安全区，只补足键盘遮住的部分。
    CGFloat automatic = list.adjustedContentInset.bottom - current.bottom;
    target.bottom = MAX(target.bottom, MAX(self.clearance, self.keyboardOverlap) - automatic);
    if (fabs(current.top - target.top) < 0.5 && fabs(current.bottom - target.bottom) < 0.5) {
        return;
    }
    BOOL atTop = list.contentOffset.y <= -list.adjustedContentInset.top + 0.5;
    list.contentInset = target;
    list.verticalScrollIndicatorInsets = target;
    if (atTop) {
        CGPoint offset = list.contentOffset;
        offset.y = -list.adjustedContentInset.top;
        list.contentOffset = offset;
    }
}
- (void)updateKeyboardAvoidance:(BOOL)focusChanged {
    UIView *input = self.focusedInput;
    UICollectionView *list = self.collectionView;
    UIWindow *window = list.window;
    CGFloat overlap = 0;
    if (window && input.isFirstResponder && [input isDescendantOfView:list] && !CGRectIsEmpty(self.keyboardFrame)) {
        // 键盘通知使用屏幕坐标，按列表在所属窗口中的实际遮挡计算，排除底栏。
        CGRect keyboard = [list convertRect:self.keyboardFrame fromCoordinateSpace:window.screen.coordinateSpace];
        overlap = CGRectGetHeight(CGRectIntersection(list.bounds, keyboard));
    }
    if (!focusChanged && fabs(overlap - self.keyboardOverlap) < 0.5) return;
    BOOL reveal = overlap > 0 && (focusChanged || overlap > self.keyboardOverlap);
    self.keyboardOverlap = overlap;
    [self syncScrollInsets];
    // 只在获焦或键盘升高时滚动，避免拖动收起键盘时把列表拉回原位。
    if (!reveal || list.isDragging) return;
    UIView *row = input;
    while (row && ![row isKindOfClass:NSHListCell.class]) row = row.superview;
    if (!row) return;
    CGRect rect = [row convertRect:row.bounds toView:list];
    [list scrollRectToVisible:CGRectInset(rect, 0, -8) animated:NO];
}
- (void)viewSafeAreaInsetsDidChange {
    [super viewSafeAreaInsetsDidChange];
    [self syncScrollInsets];
}
- (void)viewDidLayoutSubviews {
    [super viewDidLayoutSubviews];
    [self syncScrollInsets];
    [self syncLargeTitle:YES];
    for (NSHListCell *cell in self.collectionView.visibleCells) {
        UIView *field = cell.accessoryView;
        if (![field isKindOfClass:UISearchTextField.class]) continue;
        CGFloat width = MAX(100, CGRectGetWidth(cell.bounds) - 32);
        if (fabs(width - CGRectGetWidth(field.bounds)) > 0.5) {
            field.bounds = CGRectMake(0, 0, width, 38);
            cell.accessories = @[NSHTrailingView(field)];
        }
    }
}
- (void)viewWillAppear:(BOOL)animated {
    [super viewWillAppear:animated];
    [self syncScrollInsets];
    if (!self.opened) return;
    self.returning = YES;
    __weak typeof(self) weak = self;
    void (^clear)(id<UIViewControllerTransitionCoordinatorContext>) = ^(__unused id<UIViewControllerTransitionCoordinatorContext> ctx){
        NSIndexPath *path = weak.collectionView.indexPathsForSelectedItems.firstObject;
        if (path) [weak.collectionView deselectItemAtIndexPath:path animated:animated];
    };
    void (^finish)(id<UIViewControllerTransitionCoordinatorContext>) = ^(id<UIViewControllerTransitionCoordinatorContext> ctx){
        weak.returning = NO;
        if (!ctx.isCancelled) weak.opened = nil;
        [weak restore];
    };
    if (![self.transitionCoordinator animateAlongsideTransition:clear completion:finish]) {
        clear(nil);
        finish(nil);
    }
}
- (void)viewDidAppear:(BOOL)animated {
    [super viewDidAppear:animated];
    // 返回列表时，导航转场期间跳过的更新需要按当前栏高重新核对。
    self.reportedTitle = NO;
    // 通知跨平台底栏重新绑定当前可见的主列表（兼容子页推入/弹出与 Tab 切换）。
    [NSNotificationCenter.defaultCenter postNotificationName:@"NSHCScrollViewDidAppearNotification"
                                                      object:self.collectionView];
    // UIKit 在 viewDidAppear 内仍可能持有刚结束的转场协调器。
    __weak typeof(self) weak = self;
    dispatch_async(dispatch_get_main_queue(), ^{ [weak syncLargeTitle:NO]; });
}
- (void)viewWillTransitionToSize:(CGSize)size withTransitionCoordinator:(id<UIViewControllerTransitionCoordinator>)coordinator {
    [super viewWillTransitionToSize:size withTransitionCoordinator:coordinator];
    // 竖屏与横屏切换期间 transitionCoordinator 非空，syncLargeTitle 会被跳过；
    // 旋转完成后主动重新同步一次，确保大标题折叠状态与导航栏紧凑形态即时一致。
    __weak typeof(self) weak = self;
    [coordinator animateAlongsideTransition:nil completion:^(__unused id<UIViewControllerTransitionCoordinatorContext> ctx) {
        dispatch_async(dispatch_get_main_queue(), ^{ [weak syncLargeTitle:NO]; });
    }];
}
- (void)syncLeadingTitleInBar:(UINavigationBar *)bar animated:(BOOL)animated {
    UIBarButtonItem *item = bar.topItem.leftBarButtonItem;
    if (!item || !bar.topItem.leftBarButtonItems.count) return;
    if (@available(iOS 26.0, *)) {
        // 只替换第一项，让 UIKit 以显式 animated:YES 负责玻璃轮廓和内容的双向过渡。
        UIBarButtonItem *replacement;
        if ([item isKindOfClass:NSHListCompactItem.class]) {
            NSHListCompactItem *compact = (NSHListCompactItem *)item;
            if (self.collapsed && self.leadingTitle.length) {
                // 保持折叠态图标菜单与底层 expandedItem 同步（如工作区列表变更后）。
                UIButton *expandedBtn = [compact.expandedItem.customView isKindOfClass:UIButton.class]
                    ? (UIButton *)compact.expandedItem.customView
                    : nil;
                if (expandedBtn.menu && compact.menu != expandedBtn.menu) {
                    compact.menu = expandedBtn.menu;
                }
                compact.enabled = compact.expandedItem.enabled && (!expandedBtn || expandedBtn.enabled);
                compact.tintColor = compact.expandedItem.tintColor;
                compact.accessibilityLabel = compact.expandedItem.accessibilityLabel ?: expandedBtn.accessibilityLabel;
                return;
            }
            replacement = compact.expandedItem;
        } else {
            if (!self.collapsed || !self.leadingTitle.length || ![item.customView isKindOfClass:UIButton.class]) return;
            UIButton *button = (UIButton *)item.customView;
            UIButtonConfiguration *config = button.configuration;
            if (!button.menu || !config.image || ![config.title isEqual:self.leadingTitle]) return;
            NSHListCompactItem *compact = [[NSHListCompactItem alloc] initWithImage:config.image menu:button.menu];
            compact.expandedItem = item;
            compact.enabled = item.enabled && button.enabled;
            compact.tintColor = item.tintColor;
            compact.accessibilityLabel = item.accessibilityLabel ?: button.accessibilityLabel;
            replacement = compact;
        }
        if (!replacement) return;
        NSMutableArray *items = [bar.topItem.leftBarButtonItems mutableCopy];
        items[0] = replacement;
        BOOL animate = animated && bar.window && !UIAccessibilityIsReduceMotionEnabled();
        [bar.topItem setLeftBarButtonItems:items animated:animate];
        return;
    }
    if (![item.customView isKindOfClass:UIButton.class]) return;
    UIButton *button = (UIButton *)item.customView;
    UIButtonConfiguration *config = button.configuration;
    if (!button.menu || !config.image || (config.title.length && ![config.title isEqual:self.leadingTitle])) return;
    if (self.collapsed == (config.title.length == 0)) return;
    config.title = self.collapsed ? nil : self.leadingTitle;
    config.imagePadding = self.collapsed ? 0 : 4;
    // 保持 leading 内边距与展开态完全一致，避免 iOS 18 折叠/展开过渡期间图标发生水平位移。
    NSDirectionalEdgeInsets insets = config.contentInsets;
    config.contentInsets = NSDirectionalEdgeInsetsMake(
        insets.top,
        insets.leading,
        insets.bottom,
        self.collapsed ? 4 : insets.leading
    );
    button.contentHorizontalAlignment = UIControlContentHorizontalAlignmentLeading;
    button.clipsToBounds = YES;
    [self.fadingTitle removeFromSuperview];
    BOOL animate = animated && button.window && !UIAccessibilityIsReduceMotionEnabled();
    // UIKit 会立即移除旧文字。临时标签只负责淡出，折返时立即清理。
    UILabel *label = animate && self.collapsed ? [UILabel new] : nil;
    if (label) {
        label.frame = [button.titleLabel convertRect:button.titleLabel.bounds toView:button];
        label.font = button.titleLabel.font;
        label.textColor = config.baseForegroundColor ?: button.tintColor;
        label.text = self.leadingTitle;
        label.isAccessibilityElement = NO;
        self.fadingTitle = label;
        [button addSubview:label];
    }
    void (^update)(void) = ^{
        button.configuration = config;
        [button sizeToFit];
        [bar setNeedsLayout];
        [bar layoutIfNeeded];
        label.alpha = 0;
    };
    if (animate) {
        [UIView animateWithDuration:0.22 delay:0
            options:UIViewAnimationOptionAllowUserInteraction | UIViewAnimationOptionBeginFromCurrentState
            animations:update completion:^(__unused BOOL finished) { [label removeFromSuperview]; }];
    } else {
        [UIView performWithoutAnimation:update];
    }
}
- (void)scrollViewDidScroll:(UIScrollView *)scrollView {
    [self syncLargeTitle:YES];
    if (self.watchScroll && self.emit && scrollView.window) {
        CGFloat y = scrollView.contentOffset.y + scrollView.adjustedContentInset.top;
        CGFloat clamped = MAX(-2.0, MIN(56.0, y));
        if (!self.hasReportedScrollY || fabs(clamped - self.lastReportedScrollY) > 0.25) {
            self.hasReportedScrollY = YES;
            self.lastReportedScrollY = clamped;
            NSData *data = [NSJSONSerialization dataWithJSONObject:@[@"scroll", @(clamped)] options:0 error:nil];
            if (data) self.emit(self.context, data.bytes, data.length);
        }
    }
}
- (void)scrollViewWillEndDragging:(UIScrollView *)scrollView
                     withVelocity:(CGPoint)velocity
              targetContentOffset:(inout CGPoint *)targetContentOffset {
    if (!self.watchScroll || self.searchFocused) return;
    CGFloat top = scrollView.adjustedContentInset.top;
    CGFloat targetY = targetContentOffset->y + top;
    if (targetY > 0.5 && targetY < 45.5) {
        CGFloat snap = (targetY < 23.0) ? 0.0 : 46.0;
        targetContentOffset->y = snap - top;
    }
}
- (void)syncLargeTitle:(BOOL)animated {
    if (!self.watchTitle || self.multiSelecting || !self.emit || !self.collectionView.window) return;
    UINavigationBar *bar = self.navigationController.navigationBar;
    // 转场中导航栏可能已经属于另一个页面，不能把它的高度记到当前列表。
    UIViewController *page = self.navigationController.topViewController;
    if (!page.viewIfLoaded || bar.topItem != page.navigationItem || ![self.view isDescendantOfView:page.view]) return;
    // 返回大标题页时先等转场结束，避免读取前一页的小标题栏高度。
    BOOL largePage = page.navigationItem.largeTitleDisplayMode == UINavigationItemLargeTitleDisplayModeAlways;
    if (self.navigationController.transitionCoordinator || CGRectIsEmpty(bar.bounds)) return;
    if (!bar.prefersLargeTitles && !largePage) return;
    // iPhone 横屏等垂直紧凑高度下，UIKit 强制关闭大标题并常驻居中单行标题，
    // 导航栏高度始终为紧凑态不会随滚动收缩；此时直接视为已折叠，且不用紧凑栏高污染展开基准。
    BOOL compactHeight = bar.traitCollection.verticalSizeClass == UIUserInterfaceSizeClassCompact ||
        self.traitCollection.verticalSizeClass == UIUserInterfaceSizeClassCompact;
    BOOL collapsed = !bar.prefersLargeTitles || compactHeight;
    if (!collapsed) {
        // iOS 27.2 从小标题页返回后，sizeThatFits 可能一直返回小标题高度。
        // 仅用它初始化本页基准，折叠时即使字号变化也不要丢弃实测的展开高度。
        CGFloat height = CGRectGetHeight(bar.bounds);
        if (self.expandedBarHeight == 0) {
            self.expandedBarHeight = [bar sizeThatFits:bar.bounds.size].height;
        }
        // 下拉回弹会拉伸导航栏，滚动中偏移和安全区也可能相差一帧。
        // 只在列表静止于顶部时用真实栏高校准，不记录回弹或转场的中间值。
        UICollectionView *list = self.collectionView;
        if (height > self.expandedBarHeight && !list.isTracking && !list.isDecelerating &&
            fabs(list.contentOffset.y + list.adjustedContentInset.top) < 0.5) {
            self.expandedBarHeight = height;
        }
        CGFloat contraction = self.expandedBarHeight - height;
        UIFont *font = bar.largeTitleTextAttributes[NSFontAttributeName] ?: [UIFont preferredFontForTextStyle:UIFontTextStyleLargeTitle compatibleWithTraitCollection:bar.traitCollection];
        collapsed = contraction >= font.lineHeight * (self.collapsed ? 0.55 : 0.8);
    }
    BOOL changed = self.collapsed != collapsed;
    self.collapsed = collapsed;
    // 兼容静态图文菜单，响应式页面只订阅下面的状态事件。
    if (self.leadingTitle.length) [self syncLeadingTitleInBar:bar animated:animated && changed];
    // 新列表可能绑定到仍保留旧值的页面。首次显示（包括返回）回报一次实际状态。
    if (!self.notifyTitle || !self.emit || (!changed && self.reportedTitle)) return;
    self.reportedTitle = YES;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[@"largeTitle", @(collapsed)] options:0 error:nil];
    if (data) self.emit(self.context, data.bytes, data.length);
}
- (void)scrollViewWillBeginDragging:(UIScrollView *)scrollView {
    if (self.colorAnchor) {
        [self send:self.colorAnchor kind:@"dismissColor" value:NSNull.null];
        self.colorAnchor = nil;
    }
}
- (BOOL)collectionView:(UICollectionView *)list shouldHighlightItemAtIndexPath:(NSIndexPath *)path {
    return NSHListCanHighlight(self.source.rows[[self.source itemIdentifierForIndexPath:path]]);
}
- (BOOL)collectionView:(UICollectionView *)list shouldSelectItemAtIndexPath:(NSIndexPath *)path {
    return [self collectionView:list shouldHighlightItemAtIndexPath:path];
}
- (BOOL)collectionView:(UICollectionView *)list shouldBeginMultipleSelectionInteractionAtIndexPath:(NSIndexPath *)path {
    return self.multiSelecting && [self collectionView:list shouldHighlightItemAtIndexPath:path];
}
// 同一次拖动可能在一帧内跨过多行。合并 UIKit 回调，避免每行都触发整表序列化及标题布局。
- (void)flushSelection {
    NSDictionary *changes = self.selectionDelta;
    self.selectionDelta = nil;
    if (!self.emit || !self.multiSelecting || !changes.count) return;
    NSData *data = [NSJSONSerialization dataWithJSONObject:@[@"selection", changes] options:0 error:nil];
    if (data) self.emit(self.context, data.bytes, data.length);
}
- (void)selectionChanged:(NSIndexPath *)path checked:(BOOL)checked {
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    if (!key) return;
    if (!self.selectionDelta) {
        self.selectionDelta = [NSMutableDictionary dictionary];
        __weak typeof(self) weak = self;
        dispatch_async(dispatch_get_main_queue(), ^{ [weak flushSelection]; });
    }
    self.selectionDelta[key] = @(checked);
}
- (void)collectionView:(UICollectionView *)list didDeselectItemAtIndexPath:(NSIndexPath *)path {
    if (self.multiSelecting) [self selectionChanged:path checked:NO];
}
- (void)holdWheel:(UILongPressGestureRecognizer *)hold {
    if (hold.state == UIGestureRecognizerStateBegan) [self showWheel:hold.view.accessibilityIdentifier];
}
- (void)showWheel:(NSString *)key {
    NSDictionary *r = self.source.rows[key];
    if (![r[@"kind"] isEqual:@"wheel"] || [r[@"disabled"] boolValue] || self.multiSelecting) return;
    [self.collectionView endEditing:YES];
    if (self.presentedViewController || self.wheelPanel) return;
    [self send:key kind:@"activate" value:@YES];
    NSMutableArray *items = [NSMutableArray array];
    for (NSString *label in r[@"options"])
        [items addObject:@{@"id":label, @"label":label, @"disabled":@NO, @"swatch":r[@"swatches"][label] ?: NSNull.null}];
    NSDictionary *state = @{@"mode":@"Wheel", @"items":items, @"value":r[@"value"],
                            @"prompt":[@"选择" stringByAppendingString:r[@"title"]]};
    __weak typeof(self) weak = self;
    self.wheelKey = key;
    self.wheelPanel = NSHShowSelectPanel(self, state, self.resolvedAccentColor, ^(NSString *value) {
        if ([weak.source.rows[key][@"kind"] isEqual:@"wheel"]) [weak send:key kind:@"choose" value:value];
    });
}
- (void)collectionView:(UICollectionView *)list didSelectItemAtIndexPath:(NSIndexPath *)path {
    if (self.multiSelecting) {
        [self selectionChanged:path checked:YES];
        return;
    }
    if (self.dismissKeyboardOnTap) {
        [(list.window ?: list) endEditing:YES];
    }
    NSString *key = [self.source itemIdentifierForIndexPath:path];
    NSDictionary *r = self.source.rows[key];
    BOOL willActivateCard = self.cards && [r[@"kind"] isEqual:@"press"] && ![r[@"checked"] boolValue] && self.hasCheckedCard;
    if (willActivateCard) {
        // 即将切换到单选激活卡片样式时，松手立即取消系统灰色选中层，直接过渡到主题色激活态。
        self.tapped = nil;
        [list deselectItemAtIndexPath:path animated:NO];
    } else if (![r[@"kind"] isEqual:@"open"]) {
        // 快速点按时同一轮取消选中会跳过高亮。只在确认点按后短暂保留系统选中态。
        self.tapped = key;
        NSUInteger generation = ++self.tapGeneration;
        __weak typeof(self) weak = self;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 65 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
            if (weak.tapGeneration != generation || !weak.tapped) return;
            weak.tapped = nil;
            [weak restore];
        });
    }
    if ([r[@"kind"] isEqual:@"color"]) {
        NSHListCell *cell = [list cellForItemAtIndexPath:path];
        UIView *anchor = cell.accessoryView ?: cell;
        CGRect rect = [anchor convertRect:anchor.bounds toView:list.superview];
        self.colorAnchor = key;
        [self send:key kind:@"color" value:@[@(rect.origin.x), @(rect.origin.y), @(rect.size.width), @(rect.size.height)]];
        return;
    }
    if ([r[@"kind"] isEqual:@"wheel"]) {
        [self showWheel:key];
        return;
    }
    // 直接拨动 UISwitch 自带反馈，只有点按整行才需要补一次。
    if ([r[@"kind"] isEqual:@"switch"] && [r[@"haptics"] boolValue]) {
        if (!self.switchFeedback)
            self.switchFeedback = [[UIImpactFeedbackGenerator alloc] initWithStyle:UIImpactFeedbackStyleLight];
        [self.switchFeedback impactOccurred];
    }
    BOOL nextChecked = ![r[@"checked"] boolValue];
    [self send:key kind:r[@"kind"] value:@(nextChecked)];
}
- (void)refreshPulled:(UIRefreshControl *)sender {
    if (!self.emit || sender != self.collectionView.refreshControl) return;
    static const uint8_t event[] = "\"refresh\"";
    self.emit(self.context, event, sizeof(event) - 1);
}
- (void)syncRefresh:(NSDictionary *)model {
    UIRefreshControl *control = self.collectionView.refreshControl;
    if (![model[@"refreshable"] boolValue]) {
        if (control) {
            [control endRefreshing];
            self.collectionView.refreshControl = nil;
        }
        return;
    }
    if (!control) {
        control = [UIRefreshControl new];
        [control addTarget:self action:@selector(refreshPulled:) forControlEvents:UIControlEventValueChanged];
        self.collectionView.refreshControl = control;
        // 退出编辑后重新挂载时，系统可能把指示器放到列表背景后面。
        [self.collectionView bringSubviewToFront:control];
    }
    control.tintColor = self.resolvedAccentColor;
    BOOL refreshing = [model[@"refreshing"] boolValue];
    if (control.isRefreshing == refreshing) return;
    if (refreshing) [control beginRefreshing];
    else [control endRefreshing];
}
// 新列表接管导航栏或从编辑态返回时，UIKit 可能仍保留之前的折叠状态。
- (void)restoreLargeTitleAtTop {
    __weak typeof(self) weak = self;
    dispatch_async(dispatch_get_main_queue(), ^{
        UICollectionView *list = weak.collectionView;
        if (!weak.watchTitle || !list.window || weak.multiSelecting || list.isTracking || list.isDecelerating) return;
        [list layoutIfNeeded];
        if (list.contentOffset.y > -list.adjustedContentInset.top + 0.5) return;
        UINavigationBar *bar = weak.navigationController.navigationBar;
        if (!bar.prefersLargeTitles || bar.topItem.largeTitleDisplayMode != UINavigationItemLargeTitleDisplayModeAlways) return;
        [UIView performWithoutAnimation:^{
            // 高度改变后若刚好停在折叠临界点，UIKit 不会收到滚动通知。
            CGPoint top = CGPointMake(list.contentOffset.x, -list.adjustedContentInset.top);
            [list setContentOffset:CGPointMake(top.x, top.y - 1) animated:NO];
            [bar sizeToFit];
            [list setContentOffset:CGPointMake(top.x, -list.adjustedContentInset.top) animated:NO];
        }];
    });
}
- (void)update:(NSDictionary *)model {
    self.notifyActivation = [model[@"notifyActivation"] boolValue];
    self.overrideUserInterfaceStyle = [model[@"dark"] boolValue] ? UIUserInterfaceStyleDark : UIUserInterfaceStyleLight;
    unsigned color = [model[@"color"] unsignedIntValue];
    UIColor *tint = [UIColor colorWithRed:(color>>24)/255. green:((color>>16)&255)/255. blue:((color>>8)&255)/255. alpha:(color&255)/255.];
    self.tintHeader = [model[@"tintHeader"] boolValue];
    self.notifyTitle = [model[@"watchTitle"] boolValue];
    if (!self.notifyTitle) self.reportedTitle = NO;
    self.watchScroll = [model[@"watchScroll"] boolValue];
    self.searchFocused = [model[@"searchFocused"] boolValue];
    NSNumber *dismissOnTap = model[@"dismissKeyboardOnTap"];
    self.dismissKeyboardOnTap = [dismissOnTap isKindOfClass:NSNumber.class] ? dismissOnTap.boolValue : YES;
    if (!self.watchScroll) self.hasReportedScrollY = NO;
    NSString *nextLeading = [model[@"leadingTitle"] isKindOfClass:NSString.class] ? model[@"leadingTitle"] : nil;
    BOOL leadingChanged = !(self.leadingTitle == nextLeading || [self.leadingTitle isEqual:nextLeading]);
    if (leadingChanged && !nextLeading.length && self.collapsed) {
        // 动态关闭联动时立即还原已折叠的左栏按钮（兼容 iOS 26+ 与 iOS 18）。
        UINavigationBar *bar = self.navigationController.navigationBar;
        if (bar) {
            self.collapsed = NO;
            [self syncLeadingTitleInBar:bar animated:NO];
        }
    }
    self.leadingTitle = nextLeading;
    self.watchTitle = self.notifyTitle || self.leadingTitle.length;
    BOOL tintChanged = !(self.accentColor && [self.accentColor isEqual:tint]);
    self.accentColor = tint;
    if (tintChanged) {
        self.view.tintColor = tint;
        // iOS 26 的 Sheet 会为 plain 按钮另选前景色。原位同步行和分组触发器，
        // 弱引用也覆盖预取的单元格，不必在菜单收起时重载列表。
        for (UIButton *button in self.selectTriggers) {
            UIButtonConfiguration *config = button.configuration;
            config.baseForegroundColor = tint;
            button.configuration = config;
        }
    }
    NSNumber *delay = model[@"delaysContentTouches"];
    if ([delay isKindOfClass:NSNumber.class]) self.collectionView.delaysContentTouches = delay.boolValue;
    [self syncRefresh:model];
    BOOL cards = [model[@"cards"] boolValue];
    BOOL cardsChanged = (cards != self.cards);
    self.cards = cards;
    NSDictionary *cardLayout = [model[@"cardLayout"] isKindOfClass:NSDictionary.class] ? model[@"cardLayout"] : nil;
    BOOL cardLayoutChanged = !(self.cardLayout == cardLayout || [self.cardLayout isEqual:cardLayout]);
    self.cardLayout = cardLayout;
    NSArray<NSNumber *> *padding = [model[@"itemPadding"] isKindOfClass:NSArray.class] ? model[@"itemPadding"] : nil;
    BOOL paddingChanged = !(self.itemPadding == padding || [self.itemPadding isEqual:padding]);
    self.itemPadding = padding;
    BOOL editing = [model[@"editing"] boolValue];
    BOOL editingChanged = (editing != self.multiSelecting);
    BOOL reordering = [model[@"reordering"] boolValue] && !editing;
    BOOL reorderingChanged = (reordering != self.reordering);
    self.multiSelecting = editing;
    self.reordering = reordering;
    self.collectionView.allowsMultipleSelectionDuringEditing = editing;
    self.collectionView.dragInteractionEnabled = reordering;
    BOOL wantCollectionEditing = editing || reordering;
    if (editingChanged) {
        [self.collectionView endEditing:YES];
        self.selectionDelta = nil;
    }
    if (self.collectionView.isEditing != wantCollectionEditing) {
        self.collectionView.editing = wantCollectionEditing;
    }
    if (editingChanged && !editing) {
        BOOL restoreTop = self.collectionView.contentOffset.y <= -self.collectionView.adjustedContentInset.top + 0.5;
        [self syncScrollInsets];
        if (restoreTop && self.watchTitle) {
            [self restoreLargeTitleAtTop];
        } else if (self.watchTitle) {
            __weak typeof(self) weak = self;
            dispatch_async(dispatch_get_main_queue(), ^{ [weak syncLargeTitle:NO]; });
        }
    } else if (self.leadingTitle.length && !editing && (leadingChanged || self.collapsed)) {
        // NSH 任意导航栏属性刷新都可能把 leftBarButtonItems 重置回展开项；下一拍无动画补齐折叠态。
        __weak typeof(self) weak = self;
        dispatch_async(dispatch_get_main_queue(), ^{ [weak syncLargeTitle:NO]; });
    }
    NSDiffableDataSourceSnapshot *snapshot = [NSDiffableDataSourceSnapshot new];
    NSMutableDictionary *rows = [NSMutableDictionary dictionary], *groups = [NSMutableDictionary dictionary];
    NSMutableArray *reload = [NSMutableArray array];
    NSMutableArray *choices = [NSMutableArray array];
    BOOL hasCheckedCard = NO;
    BOOL checkedChanged = NO;
    for (NSDictionary *group in model[@"sections"]) {
        NSString *section = group[@"id"];
        groups[section] = group;
        [snapshot appendSectionsWithIdentifiers:@[section]];
        NSDictionary *previous = self.source.groups[section];
        BOOL refreshHeader = previous && (![previous[@"headerMenu"] isEqual:group[@"headerMenu"]] ||
                                            ![previous[@"title"] isEqual:group[@"title"]] ||
                                            ![previous[@"footer"] isEqual:group[@"footer"]]);
        if (refreshHeader) [snapshot reloadSectionsWithIdentifiers:@[section]];
        for (NSDictionary *r in group[@"rows"]) {
            NSString *key = r[@"id"];
            rows[key] = r;
            if (self.cards && !editing && [r[@"kind"] isEqual:@"press"] && [r[@"checked"] boolValue]) {
                hasCheckedCard = YES;
            }
            [snapshot appendItemsWithIdentifiers:@[key] intoSectionWithIdentifier:section];
            NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
            if (!path || refreshHeader) continue;
            if (cardsChanged || paddingChanged || reorderingChanged ||
                (tintChanged && (NSHRowUsesPrimaryTint(r) || (self.cards && [r[@"checked"] boolValue])))) {
                [reload addObject:key];
                continue;
            }
            NSHListCell *cell = [self.collectionView cellForItemAtIndexPath:path];
            UIView *control = cell.accessoryView;
            // 只变更受控值时保留原 cell，避免打断拖选、开关和取消高亮动画。
            NSDictionary *old = self.source.rows[key];
            BOOL colorRow = [r[@"kind"] isEqual:@"color"];
            BOOL inputRow = [r[@"kind"] isEqual:@"input"] || [r[@"kind"] isEqual:@"area"];
            BOOL checked = [r[@"checked"] boolValue];
            if (![r isEqual:old]) {
                NSMutableDictionary *updated = [old mutableCopy];
                updated[@"checked"] = r[@"checked"];
                // 触觉选项只影响下次点击，无需重载行。
                updated[@"haptics"] = r[@"haptics"];
                if (colorRow) updated[@"swatch"] = r[@"swatch"];
                BOOL choice = [r[@"kind"] isEqual:@"choose"];
                if (colorRow || inputRow || choice) updated[@"value"] = r[@"value"];
                if (![r isEqual:updated]) {
                    [reload addObject:key];
                    continue;
                }
                if (choice && control) [choices addObject:key];
                if (colorRow) [(NSHListColorAccessory *)control update:r tint:tint];
                if ([r[@"kind"] isEqual:@"press"] && !control) {
                    if ([old[@"checked"] boolValue] != checked) checkedChanged = YES;
                    cell.accessories = checked ? @[[UICellAccessoryCheckmark new]] : @[];
                    if (self.cards) {
                        if (!editing && checked && ![old[@"checked"] boolValue]) {
                            if ([self.tapped isEqual:key]) self.tapped = nil;
                            [self.collectionView deselectItemAtIndexPath:path animated:NO];
                        }
                        cell.backgroundConfiguration = NSHCardBackground(!editing && checked, tint);
                    }
                }
            }
            // 菜单收起时 UIKit 需要原 cell 还原预览。未聚焦的输入框也只同步文本。
            // 宿主拒绝变更时同样要回写受控值，保留输入法组合文本和相同文本的光标。
            if ([control isKindOfClass:UITextField.class]) {
                UITextField *field = (UITextField *)control;
                if (!field.markedTextRange && ![field.text isEqual:r[@"value"]]) field.text = r[@"value"];
            } else if ([control isKindOfClass:UITextView.class]) {
                UITextView *area = (UITextView *)control;
                if (!area.markedTextRange && ![area.text isEqual:r[@"value"]]) area.text = r[@"value"];
            } else if ([control isKindOfClass:UISwitch.class]) {
                UISwitch *toggle = (UISwitch *)control;
                // iOS 26 即使写入相同颜色也会中断滑块正在播放的玻璃动画。
                if (![toggle.onTintColor isEqual:tint]) toggle.onTintColor = tint;
                if (toggle.isOn != checked) [toggle setOn:checked animated:YES];
            }
        }
    }
    self.hasCheckedCard = hasCheckedCard;
    if (self.wheelPanel && ![rows[self.wheelKey] isEqual:self.source.rows[self.wheelKey]])
        [self.wheelPanel dismissViewControllerAnimated:YES completion:nil];
    self.source.groups = groups;
    self.source.rows = rows;
    // UIKit 收起菜单时仍持有原触发器。只改变选值时保留按钮、单元格和滚动手势。
    for (NSString *key in choices) {
        NSIndexPath *path = [self.source indexPathForItemIdentifier:key];
        NSHListCell *cell = [self.collectionView cellForItemAtIndexPath:path];
        if (![cell.accessoryView isKindOfClass:NSHListMenuButton.class]) continue;
        NSHListMenuButton *button = (NSHListMenuButton *)cell.accessoryView;
        NSDictionary *row = rows[key];
        UIButtonConfiguration *config = button.configuration;
        config.attributedTitle = NSHSelectTitle(row[@"value"], row[@"swatches"][row[@"value"]]);
        button.configuration = config;
        button.accessibilityValue = row[@"value"];
        button.menu = [self menu:row[@"options"] key:key kind:@"choose"];
        CGFloat maxW = self.collectionView.bounds.size.width * 0.5;
        CGFloat width = MIN([button sizeThatFits:CGSizeMake(maxW, 44)].width, maxW);
        if (width > 0 && fabs(width - button.bounds.size.width) > 0.5) {
            button.bounds = CGRectMake(0, 0, width, 44);
            cell.accessories = @[NSHTrailingView(button)];
        }
    }
    NSString *opened = model[@"opened"];
    self.opened = [opened isKindOfClass:NSString.class] && [rows[opened][@"kind"] isEqual:@"open"] && ![rows[opened][@"disabled"] boolValue] ? opened : nil;
    [snapshot reloadItemsWithIdentifiers:reload];
    NSDiffableDataSourceSnapshot *previous = self.source.snapshot;
    BOOL structural = ![snapshot.sectionIdentifiers isEqual:previous.sectionIdentifiers];
    if (!structural) {
        for (NSString *key in snapshot.sectionIdentifiers) {
            if (![[snapshot itemIdentifiersInSectionWithIdentifier:key] isEqual:[previous itemIdentifiersInSectionWithIdentifier:key]]) {
                structural = YES;
                break;
            }
        }
    }
    if (self.plain && reorderingChanged) {
        [self.collectionView setCollectionViewLayout:[self buildLayout] animated:NO];
    }
    BOOL dragActive = self.isDraggingReorder || self.collectionView.hasActiveDrag || self.collectionView.hasActiveDrop;
    if (!dragActive && (structural || cardsChanged || reload.count || snapshot.reloadedSectionIdentifiers.count))
        [self.source applySnapshot:snapshot animatingDifferences:NO];
    if (cardsChanged || (self.cards && (cardLayoutChanged || paddingChanged || editingChanged || checkedChanged || structural || reload.count))) {
        [self.collectionView.collectionViewLayout invalidateLayout];
    }
    if (structural && self.watchTitle && !editing && previous.numberOfItems) [self restoreLargeTitleAtTop];
    if (editing || self.opened || (self.tapped && !NSHListCanHighlight(rows[self.tapped]))) self.tapped = nil;
    [self syncScrollInsets];
    [self restore];
}
@end

// 只从本组件的响应链找所属页面，不接管宿主导航代理。
@interface NSHListHost : UIView
@property(nonatomic,strong) NSHListController *controller;
@property(nonatomic,assign) BOOL plain;
@property(nonatomic,assign) BOOL cards;
@property(nonatomic,weak) UIViewController *styledSheetOwner;
@property(nonatomic,weak) UIViewController *styledSheetPage;
@property(nonatomic,weak) UIViewController *styledSheetNav;
@end
@implementation NSHListHost
- (UIViewController *)sheetOwnerController {
    UIViewController *vc = self.controller.parentViewController;
    while (vc.parentViewController) vc = vc.parentViewController;
    return (vc && vc.presentingViewController && vc.sheetPresentationController) ? vc : nil;
}
- (void)restoreSheetBackground {
    if (self.styledSheetOwner.isViewLoaded) {
        self.styledSheetOwner.view.backgroundColor = UIColor.systemBackgroundColor;
    }
    if (self.styledSheetPage.isViewLoaded) {
        self.styledSheetPage.view.backgroundColor = UIColor.systemBackgroundColor;
    }
    if (self.styledSheetNav.isViewLoaded) {
        self.styledSheetNav.view.backgroundColor = nil;
    }
    self.styledSheetOwner = nil;
    self.styledSheetPage = nil;
    self.styledSheetNav = nil;
}
- (void)syncSheetBackground {
    UIViewController *sheet = [self sheetOwnerController];
    UIViewController *page = [self navigationContentController] ?: self.controller.parentViewController;
    if (!sheet || !page || !page.isViewLoaded) {
        if (self.styledSheetOwner) [self restoreSheetBackground];
        return;
    }
    CGRect frameInPage = [self convertRect:self.bounds toView:page.view];
    BOOL atTop = CGRectGetHeight(frameInPage) > 0 && CGRectGetMinY(frameInPage) <= 0.5;
    if (!atTop) return;
    // Sheet 从高档位动画缩回低档位时，内层视图会先按目标高度布局。
    // 让 Sheet 与页面宿主视图沿用列表的动态系统底色，避免底部露出纯白断层。
    UIColor *bg = self.controller.collectionView.backgroundColor;
    if (!bg) return;
    if (![sheet.view.backgroundColor isEqual:bg]) sheet.view.backgroundColor = bg;
    if (![page.view.backgroundColor isEqual:bg]) page.view.backgroundColor = bg;
    UINavigationController *nav = page.navigationController;
    if (nav.isViewLoaded && ![nav.view.backgroundColor isEqual:bg]) nav.view.backgroundColor = bg;
    self.styledSheetOwner = sheet;
    self.styledSheetPage = page;
    self.styledSheetNav = nav;
}
- (UIViewController *)navigationContentController {
    UIViewController *vc = self.controller.parentViewController;
    while (vc && vc.parentViewController
           && ![vc.parentViewController isKindOfClass:UINavigationController.class]
           && ![vc.parentViewController isKindOfClass:UITabBarController.class]) {
        vc = vc.parentViewController;
    }
    return (vc && vc.navigationController) ? vc : nil;
}
- (void)syncNavigationContentScrollView {
    if (@available(iOS 15.0, *)) {
        UIViewController *page = [self navigationContentController];
        if (!page || !page.isViewLoaded) return;
        CGRect frameInPage = [self convertRect:self.bounds toView:page.view];
        BOOL atTop = CGRectGetHeight(frameInPage) > 0 && CGRectGetMinY(frameInPage) <= 0.5;
        UICollectionView *list = self.controller.collectionView;
        if (atTop) {
            if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] != list) {
                [page setContentScrollView:list forEdge:NSDirectionalRectEdgeTop];
                if (!page.transitionCoordinator) {
                    [page.navigationController.navigationBar setNeedsLayout];
                }
            }
        } else if ([page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == list) {
            [page setContentScrollView:nil forEdge:NSDirectionalRectEdgeTop];
        }
    }
}
- (void)unlink {
    [self.controller.wheelPanel dismissViewControllerAnimated:NO completion:nil];
    [self restoreSheetBackground];
    if (@available(iOS 15.0, *)) {
        UIViewController *page = [self navigationContentController];
        if (page && [page contentScrollViewForEdge:NSDirectionalRectEdgeTop] == self.controller.collectionView) {
            [page setContentScrollView:nil forEdge:NSDirectionalRectEdgeTop];
        }
    }
    if (self.controller.parentViewController) {
        [self.controller willMoveToParentViewController:nil];
        [self.controller.view removeFromSuperview];
        [self.controller removeFromParentViewController];
    }
}
- (void)attach {
    if (!self.window || !self.controller.emit) return;
    UIResponder *owner = self.nextResponder;
    while (owner && ![owner isKindOfClass:UIViewController.class]) owner = owner.nextResponder;
    if (!owner) return;
    BOOL attachedNewOwner = (owner != self.controller.parentViewController);
    if (attachedNewOwner) {
        [self unlink];
        UIViewController *page = (UIViewController *)owner;
        [page addChildViewController:self.controller];
        self.controller.view.frame = self.bounds;
        self.controller.view.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
        [self addSubview:self.controller.view];
        [self.controller didMoveToParentViewController:page];
    }
    [self syncNavigationContentScrollView];
    [self syncSheetBackground];
    if (attachedNewOwner) {
        [NSNotificationCenter.defaultCenter postNotificationName:@"NSHCScrollViewDidAppearNotification"
                                                          object:self.controller.collectionView];
    }
}
- (void)syncHeaderTint {
    if (!self.controller.emit) return;
    UIViewController *page = [self navigationContentController];
    if (!page) return;
    NSHSyncNavigationHeaderTint(page,
                                self.controller.resolvedAccentColor,
                                self.controller.tintHeader,
                                self.controller.tintHeader || self.controller.notifyTitle);
}
- (void)didMoveToWindow {
    [super didMoveToWindow];
    [self attach];
}
- (void)layoutSubviews {
    [super layoutSubviews];
    [self attach];
    if (!CGRectEqualToRect(self.controller.view.frame, self.bounds)) self.controller.view.frame = self.bounds;
    [self.controller updateKeyboardAvoidance:NO];
    [self syncHeaderTint];
    [self syncNavigationContentScrollView];
    [self syncSheetBackground];
    [NSNotificationCenter.defaultCenter postNotificationName:@"NSHCScrollViewDidAppearNotification"
                                                      object:self.controller.collectionView];
}
@end

void *nsh_table_create(void *ctx, NSHListEmit emit) {
    NSHListHost *host = [NSHListHost new];
    host.controller = [NSHListController new];
    host.controller.context = ctx;
    host.controller.emit = emit;
    return (__bridge_retained void *)host;
}
void nsh_table_update(NSHListHost *host,const uint8_t *bytes,size_t length) {
    NSDictionary *model = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:bytes length:length] options:0 error:nil];
    BOOL plain = [model[@"plain"] boolValue];
    BOOL cards = [model[@"cards"] boolValue];
    if (plain != host.plain || cards != host.cards) {
        [host unlink];
        NSHListController *old = host.controller;
        host.controller = [NSHListController new];
        host.controller.plain = plain;
        host.controller.cards = cards;
        host.controller.context = old.context;
        host.controller.emit = old.emit;
        old.emit = NULL;
        host.plain = plain;
        host.cards = cards;
    }
    host.controller.clearance = [model[@"clearance"] doubleValue];
    host.controller.topClearance = [model[@"topClearance"] doubleValue];
    [host attach];
    [host.controller update:model];
    __weak NSHListHost *weak = host;
    dispatch_async(dispatch_get_main_queue(), ^{
        [weak syncHeaderTint];
        [weak syncSheetBackground];
        [weak.controller syncLargeTitle:NO];
    });
}
// NSH 在同一批更新结束时才提交导航项。只对同一菜单的布局做动画，
// 不替换宿主的导航项，也不保留旧菜单的回调。
void nsh_table_title_changed(NSHListHost *host) {
    [host setNeedsLayout];
    if (@available(iOS 26.0, *)) {
        if (!host.window || !host.controller.notifyTitle || UIAccessibilityIsReduceMotionEnabled()) return;
        UIViewController *page = [host navigationContentController];
        __weak UIBarButtonItem *item = page.navigationItem.leftBarButtonItem;
        NSString *key = item.accessibilityIdentifier;
        if (!key.length || page.transitionCoordinator || page != page.navigationController.topViewController) return;
        __weak NSHListHost *weak = host;
        __weak UIViewController *owner = page;
        dispatch_async(dispatch_get_main_queue(), ^{
            UIViewController *current = owner;
            UINavigationBar *bar = current.navigationController.navigationBar;
            UIBarButtonItem *next = current.navigationItem.leftBarButtonItem;
            if (!weak.window || !bar.window || !weak.controller.emit || [weak navigationContentController] != current ||
                current.transitionCoordinator || bar.topItem != current.navigationItem ||
                next == item || ![next.accessibilityIdentifier isEqual:key]) return;
            [weak syncHeaderTint];
            [UIView animateWithDuration:0.35 delay:0
                options:UIViewAnimationOptionAllowUserInteraction | UIViewAnimationOptionBeginFromCurrentState
                animations:^{ [bar layoutIfNeeded]; } completion:nil];
        });
    } else if (host.window && host.controller.notifyTitle) {
        // 旧版 iOS 在 NSH 提交新导航项后立即校准图文按钮左内边距，避免首帧闪偏。
        __weak NSHListHost *weak = host;
        dispatch_async(dispatch_get_main_queue(), ^{
            if (!weak.window || !weak.controller.emit) return;
            [weak syncHeaderTint];
            UINavigationBar *bar = [weak navigationContentController].navigationController.navigationBar;
            if (bar.window) {
                [UIView performWithoutAnimation:^{ [bar layoutIfNeeded]; }];
            }
        });
    }
}
void nsh_table_detach(NSHListHost *host) {
    host.controller.emit = NULL;
    host.controller.context = NULL;
    [host unlink];
}
