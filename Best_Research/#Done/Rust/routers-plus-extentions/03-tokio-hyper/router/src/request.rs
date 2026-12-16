pub struct Request
{
    pub method: String,
    pub path: String,
    headers: Vec<(String, String)>,
}

impl Request
{
    /// Creates a GET request for `path`.
    pub fn new(path: &str) -> Request
    {
        return Request::with_method("GET", path);
    }

    /// Creates a GET request for `path`.
    pub fn get(path: &str) -> Request
    {
        return Request::with_method("GET", path);
    }

    /// Creates a request with an explicit HTTP method and path.
    pub fn with_method(method: &str, path: &str) -> Request
    {
        return Request {
            method: String::from(method),
            path: String::from(path),
            headers: Vec::new(),
        };
    }

    /// Attaches an HTTP header to the request.
    pub fn with_header(mut self, name: &str, value: &str) -> Request
    {
        self.headers.push((String::from(name), String::from(value)));
        return self;
    }

    /// Looks up a header value by name (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str>
    {
        for (header_name, header_value) in &self.headers
        {
            if header_name.eq_ignore_ascii_case(name)
            {
                return Some(header_value.as_str());
            }
        }
        return None;
    }

    pub(crate) fn empty_reusable() -> Request
    {
        return Request {
            method: String::with_capacity(8),
            path: String::with_capacity(64),
            headers: Vec::with_capacity(16),
        };
    }

    pub(crate) fn reset_for_reuse(
        &mut self,
        method: &str,
        path: &str,
        header_pool: &mut Vec<(String, String)>,
    )
    {
        self.method.clear();
        self.method.push_str(method);
        self.path.clear();
        self.path.push_str(path);

        while let Some(mut pair) = self.headers.pop()
        {
            pair.0.clear();
            pair.1.clear();
            if header_pool.len() < 32
            {
                header_pool.push(pair);
            }
        }
    }

    pub(crate) fn push_header_reusing(
        &mut self,
        name: &str,
        value: &str,
        header_pool: &mut Vec<(String, String)>,
    )
    {
        match header_pool.pop()
        {
            Some((mut reused_name, mut reused_value)) =>
            {
                reused_name.push_str(name);
                reused_value.push_str(value);
                self.headers.push((reused_name, reused_value));
            }
            None =>
            {
                self.headers.push((String::from(name), String::from(value)));
            }
        }
    }

    // "/users/{id}" matches "/users/7" and captures ["7"] without allocating segment Vecs.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn match_pattern(&self, pattern: &str) -> Option<Vec<&str>>
    {
        let pattern_bytes = pattern.as_bytes();
        let path_bytes = self.path.as_bytes();
        let mut pattern_pos: usize = 0;
        let mut path_pos: usize = 0;
        let mut params = Vec::new();

        loop
        {
            let pattern_end = next_slash_or_end(pattern_bytes, pattern_pos);
            let path_end = next_slash_or_end(path_bytes, path_pos);

            let pattern_segment = &pattern[pattern_pos..pattern_end];
            let path_segment = &self.path[path_pos..path_end];

            if pattern_segment.starts_with('{')
            {
                params.push(path_segment);
            }
            else if pattern_segment != path_segment
            {
                return None;
            }

            let pattern_done = pattern_end == pattern_bytes.len();
            let path_done = path_end == path_bytes.len();
            if pattern_done && path_done
            {
                return Some(params);
            }
            if pattern_done != path_done
            {
                return None;
            }

            pattern_pos = pattern_end + 1;
            path_pos = path_end + 1;
        }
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
