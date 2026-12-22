//! Units: one table, each unit as a factor of its kind's base unit (temperatures also have a
//! zero point). Pints, gallons and fluid ounces are the British ones in Britain and Ireland and
//! the American ones elsewhere, unless the query says which.

use super::{Answer, Row, copy_number, number, show, splits};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Length,
    Mass,
    Temperature,
    Volume,
    Area,
    Speed,
    Time,
    Data,
    Energy,
    Power,
    Pressure,
    Angle,
}

struct Unit {
    kind: Kind,
    /// How it is written after a number.
    label: &'static str,
    /// Every way it is typed. Tried as typed first, so `MB` and `Mb` differ, then in lower case.
    names: &'static [&'static str],
    factor: f64,
    zero: f64,
}

const fn u(kind: Kind, label: &'static str, factor: f64, names: &'static [&'static str]) -> Unit {
    Unit {
        kind,
        label,
        names,
        factor,
        zero: 0.0,
    }
}

use Kind::*;

#[rustfmt::skip]
const UNITS: &[Unit] = &[
    u(Length, "mm", 0.001, &["mm", "millimetre", "millimetres", "millimeter", "millimeters"]),
    u(Length, "cm", 0.01, &["cm", "centimetre", "centimetres", "centimeter", "centimeters"]),
    u(Length, "m", 1.0, &["m", "metre", "metres", "meter", "meters"]),
    u(Length, "km", 1000.0, &["km", "kms", "kilometre", "kilometres", "kilometer", "kilometers"]),
    u(Length, "in", 0.0254, &["in", "inch", "inches", "\"", "″"]),
    u(Length, "ft", 0.3048, &["ft", "foot", "feet", "'", "′"]),
    u(Length, "yd", 0.9144, &["yd", "yds", "yard", "yards"]),
    u(Length, "mi", 1609.344, &["mi", "mile", "miles"]),
    u(Length, "nautical miles", 1852.0, &["nmi", "nautical mile", "nautical miles"]),
    u(Length, "µm", 1e-6, &["µm", "um", "micron", "microns", "micrometre", "micrometres"]),
    u(Length, "nm", 1e-9, &["nm", "nanometre", "nanometres", "nanometer", "nanometers"]),
    u(Length, "light years", 9.460_730_472_580_8e15, &["ly", "light year", "light years"]),

    u(Mass, "mg", 1e-6, &["mg", "milligram", "milligrams"]),
    u(Mass, "g", 0.001, &["g", "gram", "grams", "gramme", "grammes"]),
    u(Mass, "kg", 1.0, &["kg", "kgs", "kilo", "kilos", "kilogram", "kilograms"]),
    u(Mass, "tonnes", 1000.0, &["t", "tonne", "tonnes", "metric ton", "metric tons"]),
    u(Mass, "oz", 0.028_349_523_125, &["oz", "ounce", "ounces"]),
    u(Mass, "lb", 0.453_592_37, &["lb", "lbs", "pound", "pounds"]),
    u(Mass, "st", 6.350_293_18, &["st", "stone", "stones"]),
    u(Mass, "US tons", 907.184_74, &["us ton", "us tons", "short ton", "short tons"]),

    Unit { kind: Temperature, label: "°C", factor: 1.0, zero: 273.15,
           names: &["°c", "c", "celsius", "centigrade", "degrees c", "degrees celsius"] },
    Unit { kind: Temperature, label: "°F", factor: 5.0 / 9.0, zero: 459.67 * 5.0 / 9.0,
           names: &["°f", "f", "fahrenheit", "degrees f", "degrees fahrenheit"] },
    u(Temperature, "K", 1.0, &["k", "kelvin"]),

    u(Volume, "ml", 0.001, &["ml", "mls", "millilitre", "millilitres", "milliliter", "milliliters"]),
    u(Volume, "cl", 0.01, &["cl", "centilitre", "centilitres"]),
    u(Volume, "L", 1.0, &["l", "litre", "litres", "liter", "liters"]),
    u(Volume, "m³", 1000.0, &["m3", "m³", "cubic metre", "cubic metres", "cubic meter", "cubic meters"]),
    u(Volume, "tsp", 0.005, &["tsp", "teaspoon", "teaspoons"]),
    u(Volume, "tbsp", 0.015, &["tbsp", "tablespoon", "tablespoons"]),
    u(Volume, "US cups", 0.236_588_236_5, &["cup", "cups", "us cup", "us cups"]),
    u(Volume, "UK fl oz", 0.028_413_062_5, &["uk fl oz", "uk floz", "imperial fluid ounces"]),
    u(Volume, "US fl oz", 0.029_573_529_562_5, &["us fl oz", "us floz", "us fluid ounces"]),
    u(Volume, "UK pints", 0.568_261_25, &["uk pint", "uk pints", "imperial pint", "imperial pints"]),
    u(Volume, "US pints", 0.473_176_473, &["us pint", "us pints"]),
    u(Volume, "UK gallons", 4.546_09, &["uk gallon", "uk gallons", "imperial gallon", "imperial gallons"]),
    u(Volume, "US gallons", 3.785_411_784, &["us gallon", "us gallons"]),

    u(Area, "cm²", 1e-4, &["cm2", "cm²", "square cm", "square centimetres", "square centimeters"]),
    u(Area, "m²", 1.0, &["m2", "m²", "sqm", "sq m", "square metre", "square metres", "square meters"]),
    u(Area, "km²", 1e6, &["km2", "km²", "sq km", "square km", "square kilometres", "square kilometers"]),
    u(Area, "ha", 1e4, &["ha", "hectare", "hectares"]),
    u(Area, "sq ft", 0.092_903_04, &["ft2", "ft²", "sqft", "sq ft", "square foot", "square feet"]),
    u(Area, "acres", 4_046.856_422_4, &["acre", "acres"]),
    u(Area, "sq mi", 2_589_988.110_336, &["mi2", "mi²", "sq mi", "square mile", "square miles"]),

    u(Speed, "km/h", 1.0 / 3.6, &["km/h", "kmh", "kph", "kilometres per hour", "kilometers per hour"]),
    u(Speed, "mph", 0.447_04, &["mph", "mi/h", "miles per hour"]),
    u(Speed, "m/s", 1.0, &["m/s", "metres per second", "meters per second"]),
    u(Speed, "knots", 1852.0 / 3600.0, &["kn", "knot", "knots"]),

    u(Time, "ms", 0.001, &["ms", "millisecond", "milliseconds"]),
    u(Time, "seconds", 1.0, &["s", "sec", "secs", "second", "seconds"]),
    u(Time, "minutes", 60.0, &["min", "mins", "minute", "minutes"]),
    u(Time, "hours", 3600.0, &["h", "hr", "hrs", "hour", "hours"]),
    u(Time, "days", 86_400.0, &["day", "days"]),
    u(Time, "weeks", 604_800.0, &["week", "weeks"]),
    u(Time, "years", 31_557_600.0, &["year", "years", "yr", "yrs"]),

    u(Data, "bits", 0.125, &["bit", "bits"]),
    u(Data, "bytes", 1.0, &["B", "byte", "bytes"]),
    u(Data, "KB", 1e3, &["kB", "KB", "kb", "kilobyte", "kilobytes"]),
    u(Data, "MB", 1e6, &["MB", "mb", "megabyte", "megabytes"]),
    u(Data, "GB", 1e9, &["GB", "gb", "gigabyte", "gigabytes"]),
    u(Data, "TB", 1e12, &["TB", "tb", "terabyte", "terabytes"]),
    u(Data, "KiB", 1024.0, &["KiB", "kib", "kibibytes"]),
    u(Data, "MiB", 1_048_576.0, &["MiB", "mib", "mebibytes"]),
    u(Data, "GiB", 1_073_741_824.0, &["GiB", "gib", "gibibytes"]),
    u(Data, "TiB", 1_099_511_627_776.0, &["TiB", "tib", "tebibytes"]),
    u(Data, "Mbit", 125_000.0, &["Mb", "Mbit", "mbit", "megabit", "megabits"]),
    u(Data, "Gbit", 1.25e8, &["Gb", "Gbit", "gbit", "gigabit", "gigabits"]),

    u(Energy, "J", 1.0, &["j", "joule", "joules"]),
    u(Energy, "kJ", 1000.0, &["kj", "kilojoule", "kilojoules"]),
    u(Energy, "kcal", 4184.0, &["kcal", "calorie", "calories"]),
    u(Energy, "kWh", 3.6e6, &["kwh", "kilowatt hour", "kilowatt hours"]),
    u(Power, "W", 1.0, &["w", "watt", "watts"]),
    u(Power, "kW", 1000.0, &["kw", "kilowatt", "kilowatts"]),
    u(Power, "hp", 745.699_871_582_270_1, &["hp", "horsepower", "bhp"]),
    u(Pressure, "bar", 1e5, &["bar", "bars"]),
    u(Pressure, "psi", 6_894.757_293_168, &["psi"]),
    u(Pressure, "kPa", 1000.0, &["kpa", "kilopascal", "kilopascals"]),
    u(Pressure, "hPa", 100.0, &["hpa", "mbar", "millibar", "millibars"]),
    u(Pressure, "atm", 101_325.0, &["atm", "atmosphere", "atmospheres"]),
    u(Angle, "°", 1.0, &["°", "deg", "degree", "degrees"]),
    u(Angle, "radians", 180.0 / std::f64::consts::PI, &["rad", "radian", "radians"]),
];

/// What a lone amount is offered in, by the label it was typed in.
#[rustfmt::skip]
const USUAL: &[(&str, &[&str])] = &[
    ("mm", &["in", "cm"]), ("cm", &["in", "ft"]), ("m", &["ft", "yd"]), ("km", &["mi", "m"]),
    ("in", &["cm", "mm"]), ("ft", &["m", "cm"]), ("yd", &["m", "ft"]), ("mi", &["km", "m"]),
    ("g", &["oz", "kg"]), ("kg", &["lb", "st"]), ("oz", &["g"]), ("lb", &["kg", "st"]),
    ("st", &["kg", "lb"]), ("tonnes", &["kg", "lb"]),
    ("°C", &["°F", "K"]), ("°F", &["°C", "K"]), ("K", &["°C", "°F"]),
    ("L", &["UK pints", "US gallons"]), ("UK pints", &["ml", "L"]), ("US pints", &["ml", "L"]),
    ("UK gallons", &["L"]), ("US gallons", &["L"]), ("US cups", &["ml"]), ("tbsp", &["ml"]),
    ("tsp", &["ml"]), ("ml", &["US fl oz", "tbsp"]), ("UK fl oz", &["ml"]), ("US fl oz", &["ml"]),
    ("m²", &["sq ft"]), ("sq ft", &["m²"]), ("acres", &["ha", "m²"]), ("ha", &["acres", "m²"]),
    ("km²", &["sq mi"]), ("sq mi", &["km²"]),
    ("km/h", &["mph"]), ("mph", &["km/h"]), ("m/s", &["km/h", "mph"]), ("knots", &["km/h", "mph"]),
    ("kWh", &["kJ"]), ("kcal", &["kJ"]), ("kJ", &["kcal"]), ("hp", &["kW"]), ("kW", &["hp"]),
    ("bar", &["psi", "kPa"]), ("psi", &["bar", "kPa"]),
    ("GB", &["GiB"]), ("GiB", &["GB"]), ("TB", &["TiB"]), ("TiB", &["TB"]),
];

fn labelled(label: &str) -> Option<&'static Unit> {
    UNITS.iter().find(|u| u.label == label)
}

/// The unit typed as `name`.
fn find(name: &str, region: &str) -> Option<&'static Unit> {
    let name = name.trim().trim_end_matches('.');
    let lower = name.to_lowercase();
    // The names that mean different things in different countries.
    let british = matches!(region, "GB" | "IE");
    let local = match lower.as_str() {
        "pint" | "pints" | "pt" => Some(if british { "UK pints" } else { "US pints" }),
        "gallon" | "gallons" | "gal" => Some(if british { "UK gallons" } else { "US gallons" }),
        "fl oz" | "floz" | "fluid ounce" | "fluid ounces" => {
            Some(if british { "UK fl oz" } else { "US fl oz" })
        }
        _ => None,
    };
    if let Some(l) = local {
        return labelled(l);
    }
    let by = |n: &str| UNITS.iter().find(|u| u.names.contains(&n));
    by(name).or_else(|| by(&lower))
}

/// `5 miles`, `6 ft 1 in`, `5'11"`: amounts of one kind, added up. The unit is the first one's.
fn amount(s: &str, region: &str) -> Option<(f64, &'static Unit)> {
    let mut rest = s.trim();
    let mut total: Option<(f64, &'static Unit)> = None;
    while !rest.is_empty() {
        let (v, after) = number(rest)?;
        let after = after.trim_start();
        let end = after
            .find(|c: char| c.is_ascii_digit())
            .filter(|&i| !after[..i].trim().is_empty())
            // `m2` and `ft2` are units, not the start of another amount.
            .filter(|_| find(after, region).is_none())
            .unwrap_or(after.len());
        let unit = find(&after[..end], region)?;
        let base = v * unit.factor;
        total = Some(match total {
            None => (base, unit),
            Some((_, u)) if u.kind != unit.kind || u.kind == Temperature || v < 0.0 => return None,
            Some((t, u)) => (t + base, u),
        });
        rest = after[end..].trim_start();
    }
    let (base, unit) = total?;
    if unit.kind != Temperature && base < 0.0 {
        return None;
    }
    Some((base + unit.zero, unit))
}

fn row(base: f64, from: &str, to: &Unit) -> Row {
    let v = (base - to.zero) / to.factor;
    // A temperature is read to a tenth of a degree, and 0 °C is not 5.7e-14.
    let v = if to.kind == Temperature {
        (v * 100.0).round() / 100.0
    } else {
        v
    };
    let gap = if to.label == "°" { "" } else { " " };
    Row {
        title: format!("{}{gap}{}", show(v), to.label),
        subtitle: from.to_string(),
        copy: copy_number(v),
    }
}

pub(super) fn answer(q: &str, region: &str) -> Option<Answer> {
    // `how many km in 5 miles`
    let lower = q.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("how many ") {
        let rest = &q[q.len() - rest.len()..];
        for sep in [" are in ", " is in ", " are there in ", " in "] {
            if let Some((to, from)) = rest.split_once(sep)
                && let Some(to) = find(to, region)
            {
                let from = from.trim();
                let one = matches!(from.split(' ').next(), Some("a" | "an" | "one"));
                let from = if one {
                    format!("1 {}", from.split_once(' ')?.1)
                } else {
                    from.to_string()
                };
                return asked(&from, to, region);
            }
        }
        return None;
    }
    for (from, to) in splits(q) {
        if let Some(to) = find(to, region)
            && let Some(a) = asked(from, to, region)
        {
            return Some(a);
        }
    }
    let (base, unit) = amount(q, region)?;
    // One letter is too little to go on (`5 m`), and so is `5 in`, on its way to `5 in cm`.
    let last = q.rsplit(|c: char| c.is_ascii_digit()).next()?.trim();
    if last.chars().count() < 2 || last.eq_ignore_ascii_case("in") {
        return None;
    }
    let to = USUAL.iter().find(|(l, _)| *l == unit.label)?.1;
    let rows: Vec<Row> = to
        .iter()
        .filter_map(|l| labelled(l))
        .map(|t| row(base, q, t))
        .collect();
    Some(Answer { rows, asked: false })
}

fn asked(from: &str, to: &Unit, region: &str) -> Option<Answer> {
    let (base, unit) = amount(from, region)?;
    (unit.kind == to.kind).then(|| Answer {
        rows: vec![row(base, from, to)],
        asked: true,
    })
}

#[cfg(test)]
pub(super) fn check_table() {
    let mut seen = std::collections::HashSet::new();
    for u in UNITS {
        assert!(u.factor > 0.0, "{}", u.label);
        for n in u.names {
            assert!(seen.insert(*n), "{n} is in the table twice");
        }
    }
    for (from, to) in USUAL {
        let f = labelled(from).unwrap_or_else(|| panic!("{from}"));
        for t in *to {
            assert_eq!(labelled(t).unwrap_or_else(|| panic!("{t}")).kind, f.kind);
        }
    }
}
