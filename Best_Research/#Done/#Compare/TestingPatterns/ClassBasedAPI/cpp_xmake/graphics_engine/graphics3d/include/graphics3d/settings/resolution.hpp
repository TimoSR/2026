#pragma once

namespace graphics3d::settings
{

/// Viewport resolution in pixels (`width` x `height`).
struct Resolution
{
    /// Viewport width in pixels (must be greater than zero).
    int width;
    /// Viewport height in pixels (must be greater than zero).
    int height;

    /// Creates a custom resolution from `width` and `height` in pixels.
    static constexpr Resolution create(int width, int height)
    {
        return Resolution { width, height };
    }

    constexpr bool operator==(const Resolution&) const = default;

    /// 1920x1080 (Full HD / 1080p).
    static const Resolution FULL_HD;
    /// 2560x1440 (QHD / 1440p).
    static const Resolution QHD;
    /// 3840x2160 (4K UHD / 2160p).
    static const Resolution UHD_4K;
};

inline constexpr Resolution Resolution::FULL_HD = Resolution::create(1920, 1080);
inline constexpr Resolution Resolution::QHD = Resolution::create(2560, 1440);
inline constexpr Resolution Resolution::UHD_4K = Resolution::create(3840, 2160);

} // namespace graphics3d::settings
