pub struct LabelSize {
    pub width_millimeters: u32,
    pub height_millimeters: u32,
}

impl LabelSize {
    pub const ADDRESS_LABEL: LabelSize = LabelSize::new(89, 36);
    pub const SHIPPING_LABEL: LabelSize = LabelSize::new(102, 152);

    pub const fn new(width_millimeters: u32, height_millimeters: u32) -> LabelSize {
        let label_size = LabelSize {
            width_millimeters: width_millimeters,
            height_millimeters: height_millimeters,
        };
        return label_size;
    }

    pub fn size_text(&self) -> String {
        let size_text = format!(
            "{} x {} mm",
            self.width_millimeters, self.height_millimeters
        );
        return size_text;
    }
}
