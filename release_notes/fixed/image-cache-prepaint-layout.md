gpui: Images in a `list` or `uniform_list` inside an `image_cache` element are
laid out with that cache. They were laid out with the global cache and painted
with the element's, so each image was loaded twice.
