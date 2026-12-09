/// Viewport resolution in pixels (`width` x `height`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resolution
{
    /// Viewport width in pixels (must be greater than zero).
    pub width: i32,
    /// Viewport height in pixels (must be greater than zero).
    pub height: i32,
}

impl Resolution
{
    /// Creates a custom resolution from `width` and `height` in pixels.
    pub const fn new(width: i32, height: i32) -> Resolution
    {
        return Resolution { width, height };
    }

    /// 1920x1080 (Full HD / 1080p).
    pub const FULL_HD: Resolution = Resolution::new(1920, 1080);
    /// 2560x1440 (QHD / 1440p).
    pub const QHD: Resolution = Resolution::new(2560, 1440);
    /// 3840x2160 (4K UHD / 2160p).
    pub const UHD_4K: Resolution = Resolution::new(3840, 2160);
}
