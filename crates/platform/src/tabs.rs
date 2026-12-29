//! Bring the tab that plays something to the front of its browser.
use crate::util::hwnd;
use windows::core::*;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Accessibility::*;

/// More than any browser has around its page.
const MOST: usize = 4000;
const DEEP: usize = 16;

/// Look through the tabs of these windows for the one that `score` likes best, and select it. Says which window it is
/// in. Takes a moment, so not for the thread of the interface.
pub fn select(windows: &[isize], score: impl Fn(&str) -> u32) -> Option<isize> {
    let (best, tab) = find(windows, score).ok()??;
    choose(&tab);
    Some(best)
}

fn find(windows: &[isize], score: impl Fn(&str) -> u32) -> Result<Option<(isize, IUIAutomationElement)>> {
    unsafe {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        // A browser that hangs must not keep us waiting.
        if let Ok(ui) = ui.cast::<IUIAutomation2>() {
            let _ = ui.SetConnectionTimeout(1000);
            let _ = ui.SetTransactionTimeout(1000);
        }
        let any = ui.CreateTrueCondition()?;
        let ask = ui.CreateCacheRequest()?;
        ask.AddProperty(UIA_ControlTypePropertyId)?;
        ask.AddProperty(UIA_NamePropertyId)?;
        let mut best: Option<(u32, isize, IUIAutomationElement)> = None;
        for h in windows {
            let Ok(top) = ui.ElementFromHandle(hwnd(*h)) else { continue };
            let (mut level, mut seen) = (vec![top], 0);
            for _ in 0..DEEP {
                let mut next = vec![];
                for e in &level {
                    let Ok(kids) = e.FindAllBuildCache(TreeScope_Children, &any, &ask) else { continue };
                    for i in 0..kids.Length().unwrap_or(0) {
                        let Ok(k) = kids.GetElement(i) else { continue };
                        seen += 1;
                        match k.CachedControlType() {
                            // The page itself: large, slow, and with tabs of its own that are not the browser's.
                            Ok(t) if t == UIA_DocumentControlTypeId => {}
                            Ok(t) if t == UIA_TabItemControlTypeId => {
                                let points = k.CachedName().map_or(0, |n| score(&n.to_string()));
                                if points > best.as_ref().map_or(0, |b| b.0) {
                                    best = Some((points, *h, k));
                                }
                            }
                            _ => next.push(k),
                        }
                    }
                    if seen > MOST {
                        break;
                    }
                }
                if next.is_empty() || seen > MOST {
                    break;
                }
                level = next;
            }
        }
        Ok(best.map(|b| (b.1, b.2)))
    }
}

/// Browsers differ in what they let others do with a tab, so try one way after the other until it is selected.
fn choose(tab: &IUIAutomationElement) {
    unsafe {
        let state = tab.GetCurrentPatternAs::<IUIAutomationSelectionItemPattern>(UIA_SelectionItemPatternId).ok();
        let selected = || state.as_ref().is_some_and(|s| s.CurrentIsSelected().is_ok_and(|b| b.as_bool()));
        if selected() {
            return;
        }
        let ways: [&dyn Fn() -> bool; 3] = [
            &|| state.as_ref().is_some_and(|s| s.Select().is_ok()),
            &|| tab.GetCurrentPatternAs::<IUIAutomationLegacyIAccessiblePattern>(UIA_LegacyIAccessiblePatternId).and_then(|p| p.DoDefaultAction()).is_ok(),
            &|| tab.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId).and_then(|p| p.Invoke()).is_ok(),
        ];
        for way in ways {
            if !way() {
                continue;
            }
            // Without a way to ask, it has to be believed.
            if state.is_none() {
                return;
            }
            for _ in 0..6 {
                std::thread::sleep(std::time::Duration::from_millis(25));
                if selected() {
                    return;
                }
            }
        }
    }
}
