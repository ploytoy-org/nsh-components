#import <UIKit/UIKit.h>
#import <stddef.h>
#import <stdint.h>

typedef void (*NSHSheetEmit)(void *);

// 作为零尺寸子视图挂在 Sheet 内，跟踪真正承载它的窗口。
UIView *NSHSheetBackdropAnchor(void) NS_RETURNS_RETAINED;

// NSH 原生 Sheet 还需要在可调节控件上优先处理拖动，并在导航栏未定制右侧按钮时提供默认关闭按钮。
UIView *NSHSheetAnchor(void *ctx, NSHSheetEmit emit) NS_RETURNS_RETAINED;
void NSHSheetAnchorUpdate(UIView *view, const uint8_t *bytes, size_t len);
void NSHSheetAnchorDetach(UIView *view);
