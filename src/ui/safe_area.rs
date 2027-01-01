//! 跨平台安全区避让控制（`SafeAreaEdges` / `SafeAreaBox`）：
//! - 基于容器作用域 `cx.insets()`（在全屏横屏下自动避让刘海/灵动岛与底部指示条，在 `NativeSheet` 内自动归零不重复缩进）；
//! - 供业务按边精确控制避让范围（例如 `DockArea` 满宽铺屏时，仅左侧栏内容避让 `LEFT`、右侧栏内容避让 `RIGHT`、底栏内容避让 `BOTTOM`，背景与分割线仍直达屏幕边缘）；
//! - 供 `FloatingActionButton`、`SelectionToolbar`、`SearchBar`、`KeyboardAvoidingBar`、`TabBar`、`NativeListOptions` 统一控制或关闭自动安全区避让。

use nsh_core::{element::JsObject, prelude::*};

/// 安全区避让边集合（支持按单边独立开关或组合）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, JsObject)]
pub struct SafeAreaEdges {
    /// 避让顶部安全区 / 导航栏占位。
    pub top: bool,
    /// 避让右侧安全区（横屏刘海/圆角）。
    pub right: bool,
    /// 避让底部安全区（Home 指示条）。
    pub bottom: bool,
    /// 避让左侧安全区（横屏刘海/灵动岛）。
    pub left: bool,
}

impl SafeAreaEdges {
    /// 不避让任何安全区边（全出血布局）。
    pub const NONE: Self = Self {
        top: false,
        right: false,
        bottom: false,
        left: false,
    };

    /// 避让全部四条安全区边。
    pub const ALL: Self = Self {
        top: true,
        right: true,
        bottom: true,
        left: true,
    };

    /// 仅避让左右安全区（横屏常用）。
    pub const HORIZONTAL: Self = Self {
        top: false,
        right: true,
        bottom: false,
        left: true,
    };

    /// 仅避让上下安全区。
    pub const VERTICAL: Self = Self {
        top: true,
        right: false,
        bottom: true,
        left: false,
    };

    /// 仅避让顶部安全区。
    pub const TOP: Self = Self {
        top: true,
        right: false,
        bottom: false,
        left: false,
    };

    /// 仅避让右侧安全区（如右侧停靠栏内容）。
    pub const RIGHT: Self = Self {
        top: false,
        right: true,
        bottom: false,
        left: false,
    };

    /// 仅避让底部安全区（如底部停靠栏或贴底操作区）。
    pub const BOTTOM: Self = Self {
        top: false,
        right: false,
        bottom: true,
        left: false,
    };

    /// 仅避让左侧安全区（如左侧停靠栏内容）。
    pub const LEFT: Self = Self {
        top: false,
        right: false,
        bottom: false,
        left: true,
    };

    /// 单独开关顶部边。
    pub const fn with_top(mut self, enabled: bool) -> Self {
        self.top = enabled;
        self
    }

    /// 单独开关右侧边。
    pub const fn with_right(mut self, enabled: bool) -> Self {
        self.right = enabled;
        self
    }

    /// 单独开关底部边。
    pub const fn with_bottom(mut self, enabled: bool) -> Self {
        self.bottom = enabled;
        self
    }

    /// 单独开关左侧边。
    pub const fn with_left(mut self, enabled: bool) -> Self {
        self.left = enabled;
        self
    }

    /// 合并两个边集合（任一开启即生效）。
    pub const fn or(self, other: Self) -> Self {
        Self {
            top: self.top || other.top,
            right: self.right || other.right,
            bottom: self.bottom || other.bottom,
            left: self.left || other.left,
        }
    }

    /// 是否四条边均关闭。
    pub const fn is_empty(self) -> bool {
        !self.top && !self.right && !self.bottom && !self.left
    }

    /// 将当前边开关应用到给定的安全区 `EdgeInsets`，未启用的边归零。
    pub fn apply(self, insets: EdgeInsets) -> EdgeInsets {
        EdgeInsets {
            top: if self.top { insets.top } else { px(0.) },
            right: if self.right { insets.right } else { px(0.) },
            bottom: if self.bottom { insets.bottom } else { px(0.) },
            left: if self.left { insets.left } else { px(0.) },
        }
    }
}

/// [`SafeAreaBox`] 属性。
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SafeAreaBoxProps {
    /// 需要避让的安全区边（默认仅左右 [`SafeAreaEdges::HORIZONTAL`]；支持响应式信号动态切换）。
    #[prop(default = SafeAreaEdges::HORIZONTAL)]
    pub edges: Prop<SafeAreaEdges>,
    /// 各边额外叠加的基础内边距（默认四边均为 `0`）。
    #[prop(default)]
    pub padding: Prop<EdgeInsets>,
    /// 是否占满剩余主轴空间（默认 `false`；设为 `true` 时附加 `flex_1().min_w(0).min_h(0)`）。
    #[prop(default)]
    pub fill: Prop<bool>,
    /// 子内容。
    pub children: Prop<Children>,
}

/// 容器作用域安全区避让包装组件：按 [`SafeAreaEdges`] 动态叠加 `cx.insets()` 与可选基础内边距。
#[component]
pub fn SafeAreaBox(props: SafeAreaBoxProps, cx: Scope<NoEvent>) -> impl IntoElement {
    let edges = props.edges;
    let padding = props.padding;
    let fill = props.fill;
    view()
        .when(fill.get_untracked(), |v| {
            v.flex_1().min_w(px(0.)).min_h(px(0.))
        })
        .pt(move || {
            let e = edges.get();
            padding.get().top + if e.top { cx.insets().top } else { px(0.) }
        })
        .pr(move || {
            let e = edges.get();
            padding.get().right + if e.right { cx.insets().right } else { px(0.) }
        })
        .pb(move || {
            let e = edges.get();
            padding.get().bottom + if e.bottom { cx.insets().bottom } else { px(0.) }
        })
        .pl(move || {
            let e = edges.get();
            padding.get().left + if e.left { cx.insets().left } else { px(0.) }
        })
        .child(props.children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_area_edges_applies_selectively() {
        let insets = EdgeInsets {
            top: px(47.),
            right: px(59.),
            bottom: px(34.),
            left: px(59.),
        };
        assert_eq!(
            SafeAreaEdges::LEFT.apply(insets),
            EdgeInsets {
                top: px(0.),
                right: px(0.),
                bottom: px(0.),
                left: px(59.),
            }
        );
        assert_eq!(
            SafeAreaEdges::RIGHT.or(SafeAreaEdges::BOTTOM).apply(insets),
            EdgeInsets {
                top: px(0.),
                right: px(59.),
                bottom: px(34.),
                left: px(0.),
            }
        );
        assert_eq!(
            SafeAreaEdges::NONE.apply(insets),
            EdgeInsets {
                top: px(0.),
                right: px(0.),
                bottom: px(0.),
                left: px(0.),
            }
        );
    }
}
