use std::cell::Cell;

use super::*;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{NSClipView, NSView};
use objc2_core_graphics::CGMutablePath;
use objc2_foundation::{NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString};
use objc2_quartz_core::{CAShapeLayer, CATransaction, kCAFillRuleEvenOdd};
use objc2_web_kit::{
    WKNavigationAction, WKNavigationActionPolicy, WKNavigationDelegate, WKWebView,
    WKWebViewConfiguration, WKWebsiteDataStore,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

define_class!(
    #[unsafe(super(NSClipView))]
    #[thread_kind = MainThreadOnly]
    #[ivars = Cell<Option<NSRect>>]
    struct PreviewClip;

    impl PreviewClip {
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
            if self.ivars().get().is_some_and(|menu| {
                point.x >= menu.origin.x && point.x < menu.origin.x + menu.size.width
                    && point.y >= menu.origin.y && point.y < menu.origin.y + menu.size.height
            }) {
                None
            } else {
                unsafe { objc2::msg_send![super(self), hitTest: point] }
            }
        }
    }
);

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    struct PreviewNavigation;

    unsafe impl NSObjectProtocol for PreviewNavigation {}

    unsafe impl WKNavigationDelegate for PreviewNavigation {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            _: &WKWebView,
            action: &WKNavigationAction,
            decision: &block2::DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            let allow = unsafe {
                action.targetFrame().is_some_and(|frame| {
                    let url = action.request().URL();
                    let scheme = url.as_ref().and_then(|url| url.scheme());
                    if frame.isMainFrame() {
                        url.and_then(|url| url.absoluteString())
                            .is_some_and(|url| url.to_string() == "about:blank")
                    } else {
                        scheme.is_some_and(|scheme| {
                            matches!(scheme.to_string().as_str(), "about" | "http" | "https")
                        })
                    }
                })
            };
            decision.call((if allow {
                WKNavigationActionPolicy::Allow
            } else {
                WKNavigationActionPolicy::Cancel
            },));
        }
    }
);

pub(super) struct Preview {
    clip: Retained<PreviewClip>,
    mask: Retained<CAShapeLayer>,
    mask_bounds: Cell<Option<(Bounds<Pixels>, Bounds<Pixels>)>>,
    view: Retained<WKWebView>,
    _navigation: Retained<PreviewNavigation>,
}

impl Preview {
    pub(super) fn new(response: &Response, window: &Window, _: &App) -> Option<Self> {
        let main = MainThreadMarker::new()?;
        let handle = HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return None;
        };
        // GPUI's AppKit handle borrows the live content NSView for this window.
        let parent = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        let clip: Retained<PreviewClip> = unsafe {
            objc2::msg_send![super(PreviewClip::alloc(main).set_ivars(Cell::new(None))), initWithFrame: NSRect::ZERO]
        };
        clip.setWantsLayer(true);
        clip.setDrawsBackground(false);
        clip.setHidden(true);
        let mask = CAShapeLayer::new();
        mask.setFillRule(unsafe { kCAFillRuleEvenOdd });
        let configuration = unsafe { WKWebViewConfiguration::new(main) };
        let (view, navigation) = unsafe {
            configuration.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(main));
            let view =
                WKWebView::initWithFrame_configuration(main.alloc(), NSRect::ZERO, &configuration);
            let navigation: Retained<PreviewNavigation> =
                objc2::msg_send![main.alloc::<PreviewNavigation>(), init];
            view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*navigation)));
            clip.setDocumentView(Some(&view));
            parent.addSubview(&clip);
            view.loadHTMLString_baseURL(&NSString::from_str(&document(response)), None);
            (view, navigation)
        };
        Some(Self {
            clip,
            mask,
            mask_bounds: Cell::new(None),
            view,
            _navigation: navigation,
        })
    }

    pub(super) fn layout(
        &self,
        bounds: Bounds<Pixels>,
        visible: Bounds<Pixels>,
        menu: Option<Bounds<Pixels>>,
        _: &Window,
    ) {
        let show = visible.size.width > px(0.) && visible.size.height > px(0.);
        if show && let Some(parent) = unsafe { self.clip.superview() } {
            let coordinate = |value| f64::from(f32::from(value));
            let height = coordinate(bounds.size.height);
            let top = coordinate(bounds.top());
            let y = if parent.isFlipped() {
                top
            } else {
                parent.bounds().size.height - top - height
            };
            self.clip.setFrame(NSRect::new(
                NSPoint::new(coordinate(bounds.left()), y),
                NSSize::new(coordinate(bounds.size.width), height),
            ));
            self.view.setFrameSize(self.clip.bounds().size);
            self.apply_mask(bounds, menu);
        }
        self.clip.setHidden(!show);
    }

    fn apply_mask(&self, bounds: Bounds<Pixels>, menu: Option<Bounds<Pixels>>) {
        let geometry = menu.map(|menu| (bounds, menu));
        if geometry == self.mask_bounds.get() {
            return;
        }
        let Some(layer) = self.clip.layer() else {
            return;
        };
        self.mask_bounds.set(geometry);
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        if let Some(menu) = menu {
            let coordinate = |value| f64::from(f32::from(value));
            let rect = |flipped| {
                let y = if flipped {
                    menu.top() - bounds.top()
                } else {
                    bounds.bottom() - menu.bottom()
                };
                NSRect::new(
                    NSPoint::new(coordinate(menu.left() - bounds.left()), coordinate(y)),
                    NSSize::new(coordinate(menu.size.width), coordinate(menu.size.height)),
                )
            };
            self.clip.ivars().set(Some(self.clip.convertRect_toView(
                rect(self.clip.isFlipped()),
                unsafe { self.clip.superview() }.as_deref(),
            )));
            let path = CGMutablePath::new();
            unsafe {
                CGMutablePath::add_rect(Some(&path), std::ptr::null(), layer.bounds());
                CGMutablePath::add_rect(
                    Some(&path),
                    std::ptr::null(),
                    rect(layer.isGeometryFlipped()),
                );
                self.mask.setFrame(layer.bounds());
                self.mask.setPath(Some(&path));
                layer.setMask(Some(&self.mask));
            }
        } else {
            self.clip.ivars().set(None);
            unsafe { layer.setMask(None) };
        }
        CATransaction::commit();
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        unsafe {
            self.view.setNavigationDelegate(None);
            self.view.stopLoading();
        }
        self.clip.removeFromSuperview();
    }
}
