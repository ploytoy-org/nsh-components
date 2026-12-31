#import <UIKit/UIKit.h>
#import <stdint.h>

// 统一同步 iOS 26+ 导航栏返回按钮与左右导航项的主题色，以及旧版 iOS 图文按钮的左对齐。
void NSHSyncNavigationHeaderTint(UIViewController *page, UIColor *color, BOOL tintHeader, BOOL alignLeading);

// 零尺寸锚点视图：挂在任意 nav_page 内即可自动同步所属导航页的主题色，不依赖 NativeList。
UIView *NSHNavHeaderAnchor(void) NS_RETURNS_RETAINED;
void NSHNavHeaderAnchorUpdate(UIView *view, uint32_t rgba);
void NSHNavHeaderAnchorDetach(UIView *view);

// 零尺寸导航栏隐显锚点：仅调整 UINavigationBar 的 alpha 与交互性，不改变 isHidden 与滚动 inset。
UIView *NSHNavHeaderVisibilityAnchor(void) NS_RETURNS_RETAINED;
void NSHNavHeaderVisibilityUpdate(UIView *view, BOOL hidden);
void NSHNavHeaderVisibilityDetach(UIView *view);
