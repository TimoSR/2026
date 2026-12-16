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

    // "/users/{id}" matches "/users/7" and captures ["7"].
    pub(crate) fn match_pattern(&self, pattern: &str) -> Option<Vec<&str>>
    {
        let pattern_segments: Vec<&str> = pattern.split('/').collect();
        let path_segments: Vec<&str> = self.path.split('/').collect();
        if pattern_segments.len() != path_segments.len()
        {
            return None;
        }

        let mut params = Vec::new();
        for index in 0..pattern_segments.len()
        {
            let pattern_segment = pattern_segments[index];
            let path_segment = path_segments[index];

            if pattern_segment.starts_with('{')
            {
                params.push(path_segment);
            }
            else if pattern_segment != path_segment
            {
                return None;
            }
        }
        return Some(params);
    }
}
