/// Builds a `Metadata` map from `key => value` pairs.
#[doc(hidden)]
#[macro_export]
macro_rules! metadata
{
    ($($key:expr => $value:expr),* $(,)?) =>
    {{
        let mut map = ::std::collections::BTreeMap::new();
        $(
            map.insert($key.to_string(), $value.to_string());
        )*
        map
    }};
}
