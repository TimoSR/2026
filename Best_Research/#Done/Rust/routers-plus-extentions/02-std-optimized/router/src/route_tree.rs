use std::cmp::Ordering;

const INLINE_PARAM_CAPACITY: usize = 8;

/// Stack-allocated path parameter buffer that avoids heap allocations for typical routes.
pub(crate) struct CapturedParams<'path>
{
    inline: [&'path str; INLINE_PARAM_CAPACITY],
    inline_len: usize,
    overflow: Vec<&'path str>,
}

impl<'path> CapturedParams<'path>
{
    pub(crate) fn new() -> CapturedParams<'path>
    {
        return CapturedParams {
            inline: [""; INLINE_PARAM_CAPACITY],
            inline_len: 0,
            overflow: Vec::new(),
        };
    }

    pub(crate) fn len(&self) -> usize
    {
        if !self.overflow.is_empty()
        {
            return self.overflow.len();
        }
        return self.inline_len;
    }

    pub(crate) fn push(&mut self, value: &'path str)
    {
        if !self.overflow.is_empty()
        {
            self.overflow.push(value);
            return;
        }
        if self.inline_len < INLINE_PARAM_CAPACITY
        {
            self.inline[self.inline_len] = value;
            self.inline_len += 1;
            return;
        }
        self.overflow.reserve(INLINE_PARAM_CAPACITY * 2);
        for index in 0..self.inline_len
        {
            self.overflow.push(self.inline[index]);
        }
        self.overflow.push(value);
    }

    pub(crate) fn truncate(&mut self, new_len: usize)
    {
        if !self.overflow.is_empty()
        {
            self.overflow.truncate(new_len);
            if new_len <= INLINE_PARAM_CAPACITY
            {
                for index in 0..new_len
                {
                    self.inline[index] = self.overflow[index];
                }
                self.inline_len = new_len;
                self.overflow.clear();
            }
            return;
        }
        if new_len < self.inline_len
        {
            self.inline_len = new_len;
        }
    }

    pub(crate) fn as_slice(&self) -> &[&'path str]
    {
        if !self.overflow.is_empty()
        {
            return &self.overflow;
        }
        return &self.inline[..self.inline_len];
    }

    pub(crate) fn copy_from(&mut self, source: &CapturedParams<'path>)
    {
        let items = source.as_slice();
        if items.len() <= INLINE_PARAM_CAPACITY
        {
            self.overflow.clear();
            self.inline[..items.len()].copy_from_slice(items);
            self.inline_len = items.len();
            return;
        }
        self.overflow.clear();
        self.overflow.extend_from_slice(items);
        self.inline_len = INLINE_PARAM_CAPACITY;
    }
}

/// Metadata stored at a terminal node of the radix tree.
#[derive(Clone, Copy)]
pub(crate) struct RouteMatchMeta
{
    pub(crate) route_index: usize,
    pub(crate) static_segment_count: usize,
    pub(crate) registration_order: usize,
}

impl RouteMatchMeta
{
    /// Higher static segment count wins; ties go to the earlier-registered route.
    pub(crate) fn beats(self, other: RouteMatchMeta) -> bool
    {
        if self.static_segment_count != other.static_segment_count
        {
            return self.static_segment_count > other.static_segment_count;
        }
        return self.registration_order < other.registration_order;
    }
}

// Heap-allocated child node inside the segment-compressed radix tree.
type OwnedRouteNode = Box<RouteNode>;

struct StaticEdge
{
    // One or more complete `/`-separated static segments (never contains `{param}`).
    prefix: String,
    child: OwnedRouteNode,
}

impl StaticEdge
{
    fn first_segment(&self) -> &str
    {
        return first_segment(&self.prefix);
    }
}

struct RouteNode
{
    terminal: Option<RouteMatchMeta>,
    max_static_segments: usize,
    // Sorted by `first_segment`; every sibling has a strictly distinct first segment.
    static_children: Vec<StaticEdge>,
    param_child: Option<OwnedRouteNode>,
}

impl RouteNode
{
    fn new() -> RouteNode
    {
        return RouteNode {
            terminal: None,
            max_static_segments: 0,
            static_children: Vec::new(),
            param_child: None,
        };
    }

    fn record_subtree_specificity(&mut self, static_segment_count: usize)
    {
        if static_segment_count > self.max_static_segments
        {
            self.max_static_segments = static_segment_count;
        }
    }
}

/// Segment-aware compressed radix tree for O(path length) zero-allocation route matching.
pub(crate) struct RouteTree
{
    root: RouteNode,
    has_routes: bool,
}

impl RouteTree
{
    pub(crate) fn new() -> RouteTree
    {
        return RouteTree {
            root: RouteNode::new(),
            has_routes: false,
        };
    }

    pub(crate) fn is_empty(&self) -> bool
    {
        return !self.has_routes;
    }

    pub(crate) fn insert(&mut self, pattern: &str, meta: RouteMatchMeta)
    {
        self.has_routes = true;
        insert_into_node(&mut self.root, pattern, meta);
    }

    /// Finds the highest-specificity route matching `path` without heap allocations.
    pub(crate) fn find<'path>(
        &self,
        path: &'path str,
        best_meta: &mut Option<RouteMatchMeta>,
        best_params: &mut CapturedParams<'path>,
    )
    {
        if !self.has_routes
        {
            return;
        }
        let mut working_params = CapturedParams::new();
        search_node(
            &self.root,
            path,
            &mut working_params,
            best_meta,
            best_params,
        );
    }
}

enum PatternChunk<'pattern>
{
    StaticRun
    {
        prefix: &'pattern str,
        rest: Option<&'pattern str>,
    },
    Param
    {
        rest: Option<&'pattern str>
    },
}

/// Splits `pattern` into either a leading `{param}` segment or the longest leading
/// run of consecutive static segments (joined by `/`).
fn next_pattern_chunk(pattern: &str) -> PatternChunk<'_>
{
    let first = first_segment(pattern);
    if first.starts_with('{')
    {
        let rest = if first.len() < pattern.len()
        {
            Some(&pattern[first.len() + 1..])
        }
        else
        {
            None
        };
        return PatternChunk::Param { rest };
    }

    // Consume consecutive static segments up to the first `{param}` segment.
    let bytes = pattern.as_bytes();
    let mut scan: usize = 0;
    let mut segment_start: usize = 0;

    while scan <= bytes.len()
    {
        if scan == bytes.len() || bytes[scan] == b'/'
        {
            let segment = &pattern[segment_start..scan];
            if segment.starts_with('{')
            {
                // The static run ended right before the `/` preceding this param segment.
                let prefix_end = segment_start - 1;
                return PatternChunk::StaticRun {
                    prefix: &pattern[..prefix_end],
                    rest: Some(&pattern[segment_start..]),
                };
            }
            segment_start = scan + 1;
        }
        scan += 1;
    }

    return PatternChunk::StaticRun {
        prefix: pattern,
        rest: None,
    };
}

fn insert_into_node(node: &mut RouteNode, pattern: &str, meta: RouteMatchMeta)
{
    node.record_subtree_specificity(meta.static_segment_count);

    match next_pattern_chunk(pattern)
    {
        PatternChunk::Param { rest } =>
        {
            let child = match &mut node.param_child
            {
                Some(existing) => existing,
                None =>
                {
                    node.param_child = Some(Box::new(RouteNode::new()));
                    match &mut node.param_child
                    {
                        Some(created) => created,
                        None => return,
                    }
                }
            };
            child.record_subtree_specificity(meta.static_segment_count);
            match rest
            {
                Some(remaining) => insert_into_node(child, remaining, meta),
                None => child.terminal = Some(meta),
            }
        }
        PatternChunk::StaticRun { prefix, rest } =>
        {
            insert_static_run(node, prefix, rest, meta);
        }
    }
}

fn insert_static_run(node: &mut RouteNode, prefix: &str, rest: Option<&str>, meta: RouteMatchMeta)
{
    let incoming_first = first_segment(prefix);
    let slot_result = find_static_edge_slot(&node.static_children, incoming_first);

    match slot_result
    {
        Err(insert_at) =>
        {
            let mut child = Box::new(RouteNode::new());
            child.record_subtree_specificity(meta.static_segment_count);
            match rest
            {
                Some(remaining) => insert_into_node(&mut child, remaining, meta),
                None => child.terminal = Some(meta),
            }
            node.static_children.insert(
                insert_at,
                StaticEdge {
                    prefix: String::from(prefix),
                    child,
                },
            );
        }
        Ok(edge_index) =>
        {
            let existing_prefix = node.static_children[edge_index].prefix.clone();
            let common_len = common_segment_prefix_len(&existing_prefix, prefix);

            if common_len == existing_prefix.len() && common_len == prefix.len()
            {
                // Exact match on the existing edge prefix.
                let child = &mut node.static_children[edge_index].child;
                child.record_subtree_specificity(meta.static_segment_count);
                match rest
                {
                    Some(remaining) => insert_into_node(child, remaining, meta),
                    None => child.terminal = Some(meta),
                }
                return;
            }

            if common_len == existing_prefix.len()
            {
                // Incoming static run extends past the existing edge; descend with remainder.
                let child = &mut node.static_children[edge_index].child;
                child.record_subtree_specificity(meta.static_segment_count);
                let suffix = &prefix[common_len + 1..];
                insert_static_run(child, suffix, rest, meta);
                return;
            }

            // Split the existing edge at `common_len` so both branches share the common prefix.
            let old_edge = node.static_children.remove(edge_index);
            let existing_suffix = String::from(&existing_prefix[common_len + 1..]);

            let mut split_node = Box::new(RouteNode::new());
            split_node.record_subtree_specificity(old_edge.child.max_static_segments);
            split_node.record_subtree_specificity(meta.static_segment_count);
            split_node.static_children.push(StaticEdge {
                prefix: existing_suffix,
                child: old_edge.child,
            });

            if common_len == prefix.len()
            {
                match rest
                {
                    Some(remaining) => insert_into_node(&mut split_node, remaining, meta),
                    None => split_node.terminal = Some(meta),
                }
            }
            else
            {
                let incoming_suffix = &prefix[common_len + 1..];
                insert_static_run(&mut split_node, incoming_suffix, rest, meta);
            }

            node.static_children.insert(
                edge_index,
                StaticEdge {
                    prefix: String::from(&existing_prefix[..common_len]),
                    child: split_node,
                },
            );
        }
    }
}

fn search_node<'path>(
    node: &RouteNode,
    remaining: &'path str,
    working_params: &mut CapturedParams<'path>,
    best_meta: &mut Option<RouteMatchMeta>,
    best_params: &mut CapturedParams<'path>,
)
{
    if let Some(current_best) = *best_meta
        && node.max_static_segments < current_best.static_segment_count
    {
        return;
    }

    // 1. Try the unique matching static edge first (static segments are more specific).
    if !node.static_children.is_empty()
    {
        let seg = first_segment(remaining);
        if let Ok(edge_index) = find_static_edge_slot(&node.static_children, seg)
        {
            let edge = &node.static_children[edge_index];
            let prefix_bytes = edge.prefix.as_bytes();
            let remaining_bytes = remaining.as_bytes();

            if remaining_bytes.len() >= prefix_bytes.len()
                && &remaining_bytes[..prefix_bytes.len()] == prefix_bytes
            {
                if remaining_bytes.len() == prefix_bytes.len()
                {
                    consider_terminal(edge.child.terminal, working_params, best_meta, best_params);
                }
                else if remaining_bytes[prefix_bytes.len()] == b'/'
                {
                    let next_remaining = &remaining[prefix_bytes.len() + 1..];
                    search_node(
                        &edge.child,
                        next_remaining,
                        working_params,
                        best_meta,
                        best_params,
                    );
                }
            }
        }
    }

    // 2. Try the parameter edge if it can still match or beat/tie the best match so far.
    if let Some(param_child) = &node.param_child
    {
        if let Some(current_best) = *best_meta
            && param_child.max_static_segments < current_best.static_segment_count
        {
            return;
        }

        let seg = first_segment(remaining);
        let saved_len = working_params.len();
        working_params.push(seg);

        if seg.len() == remaining.len()
        {
            consider_terminal(param_child.terminal, working_params, best_meta, best_params);
        }
        else
        {
            let next_remaining = &remaining[seg.len() + 1..];
            search_node(
                param_child,
                next_remaining,
                working_params,
                best_meta,
                best_params,
            );
        }

        working_params.truncate(saved_len);
    }
}

fn consider_terminal<'path>(
    terminal: Option<RouteMatchMeta>,
    working_params: &CapturedParams<'path>,
    best_meta: &mut Option<RouteMatchMeta>,
    best_params: &mut CapturedParams<'path>,
)
{
    let Some(candidate) = terminal
    else
    {
        return;
    };

    let should_replace = match *best_meta
    {
        None => true,
        Some(current) => candidate.beats(current),
    };
    if should_replace
    {
        *best_meta = Some(candidate);
        best_params.copy_from(working_params);
    }
}

fn first_segment(text: &str) -> &str
{
    let bytes = text.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len()
    {
        if bytes[index] == b'/'
        {
            return &text[..index];
        }
        index += 1;
    }
    return text;
}

/// Returns the byte length of the longest common `/`-segment prefix shared by `left` and `right`.
/// Callers guarantee that `first_segment(left) == first_segment(right)`.
fn common_segment_prefix_len(left: &str, right: &str) -> usize
{
    let left_bytes = left.as_bytes();
    let right_bytes = right.as_bytes();
    let mut left_pos: usize = 0;
    let mut right_pos: usize = 0;
    let mut last_common_end: usize = 0;

    loop
    {
        let left_seg_end = next_slash_or_end(left_bytes, left_pos);
        let right_seg_end = next_slash_or_end(right_bytes, right_pos);

        if left_bytes[left_pos..left_seg_end] != right_bytes[right_pos..right_seg_end]
        {
            return last_common_end;
        }

        last_common_end = left_seg_end;

        if left_seg_end == left_bytes.len() || right_seg_end == right_bytes.len()
        {
            return last_common_end;
        }

        left_pos = left_seg_end + 1;
        right_pos = right_seg_end + 1;
    }
}

fn next_slash_or_end(bytes: &[u8], start: usize) -> usize
{
    let mut index = start;
    while index < bytes.len()
    {
        if bytes[index] == b'/'
        {
            return index;
        }
        index += 1;
    }
    return bytes.len();
}

/// Linear scan for small fanouts (cache-friendly), binary search for large fanouts.
fn find_static_edge_slot(edges: &[StaticEdge], segment: &str) -> Result<usize, usize>
{
    if edges.len() <= 8
    {
        for index in 0..edges.len()
        {
            match edges[index].first_segment().cmp(segment)
            {
                Ordering::Equal => return Ok(index),
                Ordering::Greater => return Err(index),
                Ordering::Less => continue,
            }
        }
        return Err(edges.len());
    }

    let mut low: usize = 0;
    let mut high: usize = edges.len();
    while low < high
    {
        let mid = low + (high - low) / 2;
        match edges[mid].first_segment().cmp(segment)
        {
            Ordering::Equal => return Ok(mid),
            Ordering::Less => low = mid + 1,
            Ordering::Greater => high = mid,
        }
    }
    return Err(low);
}
