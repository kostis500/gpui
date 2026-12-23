gpui: `Bounds::is_contained_within` accepts bounds that share their right or
bottom edge with the outer bounds, as it already did for the left and top edges.
