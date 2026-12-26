//! NSH 的 popup_menu_at 只接受左上角坐标。由 Win32 按菜单实际宽度对齐触发器。
use super::{Align, DropdownItem, SharedString};
use nsh_core::{Color, NodeId, desktop::menu_icon, element::run_on_main_thread};
use windows::{
    Win32::{
        Foundation::{POINT, RECT},
        Graphics::Gdi::*,
        UI::{
            HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi},
            WindowsAndMessaging::*,
        },
    },
    core::{HSTRING, Owned, PCWSTR},
};

// 外层 None 表示无法展示，内层 None 表示用户取消，不能再打开一次。
pub(super) async fn show(
    node: NodeId,
    items: Vec<DropdownItem>,
    align: Align,
) -> Option<Option<SharedString>> {
    let dark = nsh_core::element::dark();
    run_on_main_thread(move || {
        let Some(anchor) = nsh_platform_windows::element_bounds(node) else {
            return nsh_platform_windows::presenting_window().map(|_| None);
        };
        let hwnd = anchor.window;
        let mut origin = POINT::default();
        unsafe {
            ClientToScreen(hwnd, &mut origin).ok().ok()?;
        }
        let bounds = anchor.bounds;
        let px = |v: f32| (v * anchor.scale_factor).round() as i32;
        let rect = RECT {
            left: origin.x + px(bounds.origin.x.0),
            right: origin.x + px((bounds.origin.x + bounds.size.width).0),
            top: origin.y + px(bounds.origin.y.0),
            bottom: origin.y + px((bounds.origin.y + bounds.size.height).0),
        };
        let (x, horizontal) = match align {
            Align::Start => (rect.left, TPM_LEFTALIGN),
            Align::Center => (rect.left.midpoint(rect.right), TPM_CENTERALIGN),
            Align::End => (rect.right, TPM_RIGHTALIGN),
        };
        let params = TPMPARAMS {
            cbSize: size_of::<TPMPARAMS>() as u32,
            rcExclude: rect,
        };
        let side = unsafe { GetSystemMetricsForDpi(SM_CXSMICON, GetDpiForWindow(hwnd)) };
        let mut resources = Resources {
            side: side.max(1) as u32,
            dark,
            ids: vec![],
            icons: vec![],
        };
        // 菜单先于位图释放。系统自动避让触发器和屏幕边缘。
        let menu = resources.build(&items, false).ok()?;
        let flags = TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_TOPALIGN | TPM_VERTICAL | horizontal;
        let command =
            unsafe { TrackPopupMenuEx(*menu, flags.0, x, rect.bottom, hwnd, Some(&params)) };
        Some(resources.choice(command.0 as u32))
    })
    .await
    .ok()
    .flatten()
}

struct Resources {
    side: u32,
    dark: bool,
    ids: Vec<SharedString>,
    icons: Vec<Owned<HBITMAP>>,
}

impl Resources {
    fn choice(&self, command: u32) -> Option<SharedString> {
        self.ids.get(command.checked_sub(1)? as usize).cloned()
    }

    fn build(
        &mut self,
        items: &[DropdownItem],
        disabled: bool,
    ) -> windows::core::Result<Owned<HMENU>> {
        let menu = unsafe { Owned::new(CreatePopupMenu()?) };
        self.append(*menu, items, disabled)?;
        Ok(menu)
    }

    fn append(
        &mut self,
        menu: HMENU,
        items: &[DropdownItem],
        parent_disabled: bool,
    ) -> windows::core::Result<()> {
        let mut after_group = false;
        for (index, item) in items.iter().enumerate() {
            let disabled = parent_disabled || item.disabled;
            let group = item.inline && !item.items.is_empty();
            if index > 0 && (group || after_group) {
                unsafe {
                    AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null())?;
                }
            }
            after_group = group;
            if group {
                self.append(menu, &item.items, disabled)?;
                continue;
            }
            let mut flags = MF_STRING;
            if disabled {
                flags |= MF_GRAYED;
            }
            let label = HSTRING::from(item.label.replace('&', "&&"));
            if item.items.is_empty() {
                if item.checked == Some(true) {
                    flags |= MF_CHECKED;
                }
                self.ids.push(item.id.clone());
                unsafe {
                    AppendMenuW(menu, flags, self.ids.len(), &label)?;
                }
            } else {
                let sub = self.build(&item.items, disabled)?;
                unsafe {
                    AppendMenuW(menu, flags | MF_POPUP, sub.0 as usize, &label)?;
                }
                // 添加成功后，父菜单负责递归销毁子菜单。
                std::mem::forget(sub);
            }
            if let Some(svg) = &item.svg
                && let Some(bitmap) = self.bitmap(svg, disabled)
            {
                let info = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_BITMAP,
                    hbmpItem: *bitmap,
                    ..Default::default()
                };
                unsafe {
                    let position = GetMenuItemCount(Some(menu)) - 1;
                    let _ = SetMenuItemInfoW(menu, position as u32, true, &info);
                }
                self.icons.push(bitmap);
            }
        }
        Ok(())
    }

    fn bitmap(&self, svg: &str, disabled: bool) -> Option<Owned<HBITMAP>> {
        let side = self.side;
        let raster = nsh_core::svg::rasterize(svg.as_bytes(), side).ok()?;
        let mut pixels = menu_icon::canvas(&raster.pixels, raster.width, raster.height, side);
        let rgb = if self.dark {
            if disabled { 0x808080 } else { 0xffffff }
        } else {
            unsafe {
                GetSysColor(if disabled {
                    COLOR_GRAYTEXT
                } else {
                    COLOR_MENUTEXT
                })
            }
        };
        let [r, g, b, _] = rgb.to_le_bytes();
        menu_icon::tint(&mut pixels, Color::rgba(r, g, b, 255));
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side as i32,
                biHeight: -(side as i32),
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        // 负高度表示从上往下存储，tint 输出的预乘 BGRA 可直接复制到 32 位 DIB。
        let mut bits = std::ptr::null_mut();
        unsafe {
            let bitmap =
                Owned::new(CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?);
            if bits.is_null() {
                return None;
            }
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast(), pixels.len());
            Some(bitmap)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_dropdown_keeps_icons_groups_and_action_ids() {
        let items = [
            DropdownItem::section(
                "",
                [DropdownItem::new("new", "新建").svg(crate::ui::IconName::Plus.markup())],
            ),
            DropdownItem::submenu(
                "显示方式",
                [
                    DropdownItem::new("compact", "紧凑列表").checked(true),
                    DropdownItem::new("disabled", "紧凑列表").disabled(true),
                ],
            ),
        ];
        let mut resources = Resources {
            side: 16,
            dark: false,
            ids: vec![],
            icons: vec![],
        };
        let menu = resources.build(&items, false).unwrap();
        assert_eq!(resources.choice(0), None);
        unsafe {
            let mut info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_BITMAP,
                ..Default::default()
            };
            GetMenuItemInfoW(*menu, 0, true, &mut info).unwrap();
            assert!(!info.hbmpItem.is_invalid());
            assert_eq!(GetMenuItemCount(Some(*menu)), 3);
            assert_ne!(GetMenuState(*menu, 1, MF_BYPOSITION) & MF_SEPARATOR.0, 0);
            let sub = GetSubMenu(*menu, 2);
            assert!(!sub.is_invalid());
            assert_ne!(GetMenuState(sub, 0, MF_BYPOSITION) & MF_CHECKED.0, 0);
            assert_ne!(GetMenuState(sub, 1, MF_BYPOSITION) & MF_GRAYED.0, 0);
            assert_eq!(
                resources.choice(GetMenuItemID(sub, 0)).as_deref(),
                Some("compact")
            );
        }
    }
}
