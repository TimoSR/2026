//the orphan rule: a crate may write `impl Trait for Type` only when it owns the trait or the type
//this crate (`modules`) owns neither `printer::tricks::IDescribeContract` nor `supplies::InkColor`
use printer;
use supplies;

//does not compile, error E0117:
//"only traits defined in the current crate can be implemented for types defined outside of the crate"
//impl printer::tricks::IDescribeContract for supplies::InkColor {
//    fn describe(&self) -> String {
//        return "ink".to_string();
//    }
//}

//workaround 1: wrap the foreign type in a type this crate owns
//the impl is now "foreign trait for our own type", which is allowed
pub struct DescribableInkColor {
    pub color: supplies::InkColor,
}

impl printer::tricks::IDescribeContract for DescribableInkColor {
    fn describe(&self) -> String {
        let description = match self.color {
            supplies::InkColor::Black => "black ink",
            supplies::InkColor::Cyan => "cyan ink",
        };
        return description.to_string();
    }
}

//workaround 2: define a trait this crate owns
//the impl is now "our own trait for a foreign type", which is also allowed
pub trait IRefillContract {
    fn refill_hint(&self) -> String;
}

impl IRefillContract for supplies::InkColor {
    fn refill_hint(&self) -> String {
        let hint = match self {
            supplies::InkColor::Black => "refill with the black bottle",
            supplies::InkColor::Cyan => "refill with the cyan bottle",
        };
        return hint.to_string();
    }
}
