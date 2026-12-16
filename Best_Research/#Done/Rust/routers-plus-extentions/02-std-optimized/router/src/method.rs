/// Standard HTTP verbs mapped to compact array slots for O(1) router dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardMethod
{
    Get = 0,
    Post = 1,
    Put = 2,
    Patch = 3,
    Delete = 4,
    Head = 5,
    Options = 6,
}

pub(crate) const STANDARD_METHOD_COUNT: usize = 7;

// Macro suggestion: a declarative macro could define the standard verb table
// (variant, canonical `&'static str`, and index) in one place instead of
// repeating the seven arms across `from_str_ignore_case` and `as_str`.
impl StandardMethod
{
    /// Parses a standard HTTP method without allocating.
    pub fn from_str_ignore_case(raw: &str) -> Option<StandardMethod>
    {
        match raw.len()
        {
            3 =>
            {
                if raw.eq_ignore_ascii_case("GET")
                {
                    return Some(StandardMethod::Get);
                }
                if raw.eq_ignore_ascii_case("PUT")
                {
                    return Some(StandardMethod::Put);
                }
                return None;
            }
            4 =>
            {
                if raw.eq_ignore_ascii_case("POST")
                {
                    return Some(StandardMethod::Post);
                }
                if raw.eq_ignore_ascii_case("HEAD")
                {
                    return Some(StandardMethod::Head);
                }
                return None;
            }
            5 =>
            {
                if raw.eq_ignore_ascii_case("PATCH")
                {
                    return Some(StandardMethod::Patch);
                }
                return None;
            }
            6 =>
            {
                if raw.eq_ignore_ascii_case("DELETE")
                {
                    return Some(StandardMethod::Delete);
                }
                return None;
            }
            7 =>
            {
                if raw.eq_ignore_ascii_case("OPTIONS")
                {
                    return Some(StandardMethod::Options);
                }
                return None;
            }
            _ => return None,
        }
    }

    pub const fn index(self) -> usize
    {
        return self as usize;
    }

    pub const fn as_str(self) -> &'static str
    {
        match self
        {
            StandardMethod::Get => return "GET",
            StandardMethod::Post => return "POST",
            StandardMethod::Put => return "PUT",
            StandardMethod::Patch => return "PATCH",
            StandardMethod::Delete => return "DELETE",
            StandardMethod::Head => return "HEAD",
            StandardMethod::Options => return "OPTIONS",
        }
    }
}

/// An HTTP method, avoiding heap allocations for standard verbs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpMethod
{
    Standard(StandardMethod),
    Custom(String),
}

impl HttpMethod
{
    pub fn parse(raw: &str) -> HttpMethod
    {
        if let Some(standard) = StandardMethod::from_str_ignore_case(raw)
        {
            return HttpMethod::Standard(standard);
        }
        return HttpMethod::Custom(raw.to_ascii_uppercase());
    }

    pub fn as_str(&self) -> &str
    {
        match self
        {
            HttpMethod::Standard(standard) => return standard.as_str(),
            HttpMethod::Custom(custom) => return custom.as_str(),
        }
    }

    pub fn matches_str(&self, raw: &str) -> bool
    {
        match self
        {
            HttpMethod::Standard(standard) =>
            {
                return StandardMethod::from_str_ignore_case(raw) == Some(*standard);
            }
            HttpMethod::Custom(custom) => return custom.eq_ignore_ascii_case(raw),
        }
    }
}
