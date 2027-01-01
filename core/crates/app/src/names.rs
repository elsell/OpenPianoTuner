//! What each method, temperament and order is called and what is said about it.

use crate::curves::Table;
use crate::words::{Say, say};
use openpianotuner_tuning::{CurveMethod, KeyboardFit, Order, PassAdvice, PastTemperament, RaiseRule, StringFit, Temperament};

pub struct Named {
    pub title: Say,
    pub about: Say,
}
fn named(title: Say, about: Say) -> Named {
    Named { title, about }
}

pub fn curve(m: CurveMethod) -> Named {
    match m {
        CurveMethod::ReblitzOctaves => named(say::curve_reblitz(), say::curve_reblitz_about()),
        CurveMethod::OctaveBlend => named(say::curve_blend(), say::curve_blend_about()),
        CurveMethod::IntervalWeighted => named(say::curve_interval_weighted(), say::curve_interval_weighted_about()),
        CurveMethod::PureTwelfths => named(say::curve_pure_twelfths(), say::curve_pure_twelfths_about()),
        CurveMethod::RegisterMix => named(say::curve_register_mix(), say::curve_register_mix_about()),
        CurveMethod::SixAs => named(say::curve_six_as(), say::curve_six_as_about()),
        CurveMethod::TwoIntervals => named(say::curve_two_intervals(), say::curve_two_intervals_about()),
        CurveMethod::LeastRoughness => named(say::curve_least_roughness(), say::curve_least_roughness_about()),
        CurveMethod::LowestEntropy => named(say::curve_lowest_entropy(), say::curve_lowest_entropy_about()),
    }
}
/// The name of a curve in the middle of a sentence.
pub fn curve_inside(m: CurveMethod) -> Say {
    match m {
        CurveMethod::ReblitzOctaves => say::curve_reblitz_inside(),
        CurveMethod::OctaveBlend => say::curve_blend_inside(),
        CurveMethod::IntervalWeighted => say::curve_interval_weighted_inside(),
        CurveMethod::PureTwelfths => say::curve_pure_twelfths_inside(),
        CurveMethod::RegisterMix => say::curve_register_mix_inside(),
        CurveMethod::SixAs => say::curve_six_as_inside(),
        CurveMethod::TwoIntervals => say::curve_two_intervals_inside(),
        CurveMethod::LeastRoughness => say::curve_least_roughness_inside(),
        CurveMethod::LowestEntropy => say::curve_lowest_entropy_inside(),
    }
}
pub fn table(t: Table) -> Named {
    match t {
        Table::None => named(say::curve_table_none(), say::curve_table_none_about()),
        Table::Light => named(say::curve_table_light(), say::curve_table_light_about()),
        Table::Medium => named(say::curve_table_medium(), say::curve_table_medium_about()),
    }
}
pub fn keyboard_fit(f: KeyboardFit) -> Named {
    match f {
        KeyboardFit::TwoLines => named(say::keyboard_fit_lines(), say::keyboard_fit_lines_about()),
        KeyboardFit::FollowReadings => named(say::keyboard_fit_readings(), say::keyboard_fit_readings_about()),
        KeyboardFit::EachString => named(say::keyboard_fit_own(), say::keyboard_fit_own_about()),
    }
}
pub fn string_fit(f: StringFit) -> Named {
    match f {
        StringFit::WeightedLine => named(say::string_fit_weighted(), say::string_fit_weighted_about()),
        StringFit::StraightLine => named(say::string_fit_straightest(), say::string_fit_straightest_about()),
        StringFit::LongLook => named(say::string_fit_longer(), say::string_fit_longer_about()),
        StringFit::PartialPairs => named(say::string_fit_pairs(), say::string_fit_pairs_about()),
    }
}
pub fn temperament(t: Temperament) -> Named {
    match t {
        Temperament::Equal => named(say::temperament_equal(), say::temperament_equal_about()),
        Temperament::Koval13 => named(say::temperament_koval(), say::temperament_koval_about()),
        Temperament::Moore => named(say::temperament_moore(), say::temperament_moore_about()),
        Temperament::Ebvt3 => named(say::temperament_ebvt(), say::temperament_ebvt_about()),
        Temperament::Coleman11 => named(say::temperament_coleman(), say::temperament_coleman_about()),
        Temperament::Broadwood => named(say::temperament_broadwood(), say::temperament_broadwood_about()),
        Temperament::Young1 => named(say::temperament_young_1(), say::temperament_young_1_about()),
        Temperament::Young2 => named(say::temperament_young_2(), say::temperament_young_2_about()),
        Temperament::Vallotti => named(say::temperament_vallotti(), say::temperament_vallotti_about()),
        Temperament::Kirnberger3 => named(say::temperament_kirnberger(), say::temperament_kirnberger_about()),
        Temperament::Werckmeister3 => named(say::temperament_werckmeister(), say::temperament_werckmeister_about()),
        Temperament::QuarterCommaMeantone => named(say::temperament_meantone(), say::temperament_meantone_about()),
    }
}
/// The years of the music it suits, which isn't when it was made. `None` for modern ones, which have no period of their own.
pub fn music(t: Temperament) -> Option<Say> {
    Some(match t {
        Temperament::Koval13 | Temperament::Ebvt3 | Temperament::Coleman11 => return None,
        Temperament::Equal => say::temperament_equal_music(),
        Temperament::Moore => say::temperament_moore_music(),
        Temperament::Broadwood => say::temperament_broadwood_music(),
        Temperament::Young1 => say::temperament_young_1_music(),
        Temperament::Young2 => say::temperament_young_2_music(),
        Temperament::Vallotti => say::temperament_vallotti_music(),
        Temperament::Kirnberger3 => say::temperament_kirnberger_music(),
        Temperament::Werckmeister3 => say::temperament_werckmeister_music(),
        Temperament::QuarterCommaMeantone => say::temperament_meantone_music(),
    })
}
/// The same in a list to pick from, with the one that fits nearly everyone marked.
pub fn temperament_in_list(t: Temperament) -> Say {
    let title = temperament(t).title;
    if t == Temperament::Equal { say::recommended(title) } else { title }
}
pub fn past_temperament(t: PastTemperament) -> Say {
    match t {
        PastTemperament::Known(t) => temperament(t).title,
        PastTemperament::SixthCommaMeantone => say::temperament_sixth_comma(),
        PastTemperament::NoneOfThese => say::last_other(),
    }
}
pub fn raise(r: RaiseRule) -> Named {
    match r {
        RaiseRule::Off => named(say::raise_off(), say::raise_off_about()),
        RaiseRule::SixKeysBelow => named(say::raise_six_below(), say::raise_six_below_about()),
        RaiseRule::LastSeven => named(say::raise_last_seven(), say::raise_last_seven_about()),
        RaiseRule::OwnFlatness => named(say::raise_own(), say::raise_own_about()),
        RaiseRule::EveryEighth => named(say::raise_every_eighth(), say::raise_every_eighth_about()),
        RaiseRule::BridgeModel => named(say::raise_bridge(), say::raise_bridge_about()),
    }
}
pub fn advice(a: PassAdvice) -> Say {
    match a {
        PassAdvice::CloseToPitch => say::raise_advice_close(),
        PassAdvice::OnePass => say::raise_advice_one(),
        PassAdvice::RaiseThenFine => say::raise_advice_fine(),
        PassAdvice::RaiseSweepFine => say::raise_advice_sweep(),
        PassAdvice::RoughFirst => say::raise_advice_rough(),
    }
}
pub fn order(o: Order) -> Named {
    match o {
        Order::Free => named(say::order_free(), say::order_free_about()),
        Order::UpFromA0 => named(say::order_up(), say::order_up_about()),
        Order::TenorThenBass => named(say::order_tenor(), say::order_tenor_about()),
        Order::Thirds => named(say::order_thirds(), say::order_thirds_about()),
        Order::BeatWindows => named(say::order_windows(), say::order_windows_about()),
        Order::FourthsAndFifths => named(say::order_circle(), say::order_circle_about()),
    }
}
