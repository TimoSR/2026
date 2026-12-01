#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution
{
    pub width: i32,
    pub height: i32,
}

impl Resolution
{
    pub const fn new(width: i32, height: i32) -> Resolution
    {
        return Resolution { width, height };
    }

    pub const FULL_HD: Resolution = Resolution::new(1920, 1080);
    pub const QHD: Resolution = Resolution::new(2560, 1440);
    pub const UHD_4K: Resolution = Resolution::new(3840, 2160);
}
