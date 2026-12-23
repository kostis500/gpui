use crate::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, ImageCacheProvider,
    InspectorElementId, LayoutId, ParentElement, Pixels, Style, StyleRefinement, Styled, Window,
};
use refineable::Refineable;
use smallvec::SmallVec;

/// An image cache element, all its child img elements will use the cache specified by this element.
/// Note that this could as simple as passing an `Entity<T: ImageCache>`
pub fn image_cache(image_cache_provider: impl ImageCacheProvider) -> ImageCacheElement {
    ImageCacheElement {
        image_cache_provider: Box::new(image_cache_provider),
        style: StyleRefinement::default(),
        children: SmallVec::default(),
    }
}

/// An image cache element.
pub struct ImageCacheElement {
    image_cache_provider: Box<dyn ImageCacheProvider>,
    style: StyleRefinement,
    children: SmallVec<[AnyElement; 2]>,
}

impl ParentElement for ImageCacheElement {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

impl Styled for ImageCacheElement {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Element for ImageCacheElement {
    type RequestLayoutState = SmallVec<[LayoutId; 4]>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let image_cache = self.image_cache_provider.provide(window, cx);
        window.with_image_cache(Some(image_cache), |window| {
            let child_layout_ids = self
                .children
                .iter_mut()
                .map(|child| child.request_layout(window, cx))
                .collect::<SmallVec<_>>();
            let mut style = Style::default();
            style.refine(&self.style);
            let layout_id = window.request_layout(style, child_layout_ids.iter().copied(), cx);
            (layout_id, child_layout_ids)
        })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        // Elements such as `uniform_list` lay out their children during prepaint.
        let image_cache = self.image_cache_provider.provide(window, cx);
        window.with_image_cache(Some(image_cache), |window| {
            for child in &mut self.children {
                child.prepaint(window, cx);
            }
        })
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let image_cache = self.image_cache_provider.provide(window, cx);
        window.with_image_cache(Some(image_cache), |window| {
            for child in &mut self.children {
                child.paint(window, cx);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        App, Context, Entity, ImageCache, ImageCacheError, RenderImage, Resource, TestAppContext,
        Window, div, image_cache, img, prelude::*, px, size, uniform_list,
    };
    use std::sync::Arc;

    struct ReadyImageCache(Arc<RenderImage>);

    impl ImageCache for ReadyImageCache {
        fn load(
            &mut self,
            _: &Resource,
            _: &mut Window,
            _: &mut App,
        ) -> Option<Result<Arc<RenderImage>, ImageCacheError>> {
            Some(Ok(self.0.clone()))
        }
    }

    struct ImageList {
        cache: Entity<ReadyImageCache>,
    }

    impl Render for ImageList {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            image_cache(self.cache.clone()).size_full().child(
                uniform_list("images", 1, |range, _, _| {
                    range
                        .map(|_| {
                            div().flex().child(
                                div()
                                    .debug_selector(|| "IMAGE".into())
                                    .child(img("image.png")),
                            )
                        })
                        .collect()
                })
                .size_full(),
            )
        }
    }

    /// `uniform_list` lays out its rows during prepaint.
    #[gpui::test]
    fn children_laid_out_in_prepaint_use_the_cache(cx: &mut TestAppContext) {
        let (_, mut cx) = cx.add_window_view(|_, cx| ImageList {
            cache: cx.new(|_| ReadyImageCache(Arc::new(RenderImage::for_test(1, 40, 20)))),
        });
        cx.run_until_parked();
        let bounds = cx.debug_bounds("IMAGE").unwrap();
        assert_eq!(bounds.size, size(px(40.), px(20.)));
    }
}
