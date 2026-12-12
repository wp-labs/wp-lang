use super::common::parse_fixed;
use crate::ast::WplSep;
use crate::eval::runtime::field::FieldEvalUnit;
use crate::eval::value::parse_def::PatternParser;
use crate::eval::value::parser::physical::time::gen_time;
use crate::generator::{FieldGenConf, GenChannel};
use crate::parser::error::WplCodeResult;
use crate::winnow::Parser;
use chrono::format::Fixed;
use chrono::{Datelike, FixedOffset, NaiveDate, NaiveTime};
use winnow::ascii::{alpha1, digit1, multispace0, multispace1};
use winnow::combinator::{alt, dispatch, fail, opt, peek, preceded};
use winnow::error::StrContext;
use winnow::stream::Stream as _;
use winnow::token::literal;
use wp_model_core::model::FNameStr;
use wp_model_core::model::{DataField, DateTimeValue};
use wp_primitives::WResult;
use wp_primitives::symbol::ctx_desc;

/// 解析 RFC3339（chrono 的 relaxed 变体：允许空格分隔、缺冒号偏移、`UTC` 后缀）。
///
/// 时钟偏移统一按字面量落成 `FixedOffset`；按 RFC3339 表示「偏移未知」的 `-00:00`
/// 也会被解析成 `+00:00`（项目约定：未知偏移只由「原文根本没有偏移」表达）。
pub fn parse_rfc3339(data: &mut &str) -> WResult<DateTimeValue> {
    let items = &[chrono::format::Item::Fixed(Fixed::RFC3339)];
    // `map_err(|e| e.into())` is a no-op here; just use `?`
    let dt = parse_fixed(data, items)?;
    Ok(dt.into())
}

pub fn parse_rfc2822(data: &mut &str) -> WResult<DateTimeValue> {
    let items = &[chrono::format::Item::Fixed(Fixed::RFC2822)];
    let dt = parse_fixed(data, items)?;
    Ok(dt.into())
}

pub fn parse_time(data: &mut &str) -> WResult<DateTimeValue> {
    alt((
        parse_rfc3339.context(StrContext::Label("parse_rfc3339")),
        parse_rfc2822.context(StrContext::Label("parse_rfc2822")),
        parse_timep.context(StrContext::Label("parse_timep")),
    ))
    .parse_next(data)
}

fn parse_timep(data: &mut &str) -> WResult<DateTimeValue> {
    parse_timep_inner(data, true)
}

fn parse_timep_inner(data: &mut &str, allow_fraction: bool) -> WResult<DateTimeValue> {
    let date = preceded(
        multispace0,
        alt((parse_date_1, parse_date_2, parse_date_3, parse_date_4)),
    )
    .parse_next(data)?;
    let (h, min, s) = (multispace0, digit1, ":", digit1, ":", digit1)
        .map(|x| (x.1, x.3, x.5))
        .parse_next(data)?;
    let nanos = if allow_fraction {
        opt(parse_fraction).parse_next(data)?.unwrap_or(0)
    } else {
        0
    };
    let zone = opt(alt((parse_zone_utc_z, parse_zone_numeric))).parse_next(data)?;

    let hour = parse_u32_digits(h).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let minute = parse_u32_digits(min).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let second = parse_u32_digits(s).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let time = NaiveTime::from_hms_nano_opt(hour, minute, second, nanos).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    Ok(DateTimeValue::from_parts(date.and_time(time), zone))
}

// ----- helpers moved from old time.rs -----

fn parse_fraction(data: &mut &str) -> WResult<u32> {
    preceded(".", digit1)
        .map(|digits: &str| fraction_to_nanos(digits))
        .parse_next(data)
}

fn fraction_to_nanos(digits: &str) -> u32 {
    let kept = &digits[..digits.len().min(9)];
    let nanos = parse_u32_digits(kept).unwrap_or(0);
    nanos * 10u32.pow((9 - kept.len()) as u32)
}

fn parse_u32_digits(digits: &str) -> Option<u32> {
    let mut value = 0u32;
    for &b in digits.as_bytes() {
        if !b.is_ascii_digit() {
            return None;
        }
        value = value.checked_mul(10)?.checked_add((b - b'0') as u32)?;
    }
    Some(value)
}

fn parse_zone_utc_z(data: &mut &str) -> WResult<FixedOffset> {
    let _ = literal("Z").parse_next(data)?;
    Ok(FixedOffset::east_opt(0).expect("UTC offset is always valid"))
}

// ±HH / ±HHMM / ±HH:MM
fn parse_zone_numeric(data: &mut &str) -> WResult<FixedOffset> {
    let (_, sign, hour, minute) = (
        multispace0,
        alt((literal("+"), literal("-"))),
        digit1,
        opt(preceded(literal(":"), digit1)),
    )
        .parse_next(data)?;

    zone_from_parts(sign, hour, minute).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time zone parse fail",
        ))
    })
}

fn zone_from_parts(sign: &str, hour: &str, minute: Option<&str>) -> Option<FixedOffset> {
    let negative = sign == "-";
    let (h, m) = match minute {
        Some(m) => {
            if hour.len() > 2 || m.len() > 2 {
                return None;
            }
            (hour.parse::<i32>().ok()?, m.parse::<i32>().ok()?)
        }
        None => match hour.len() {
            1 | 2 => (hour.parse::<i32>().ok()?, 0),
            4 => (
                hour[..2].parse::<i32>().ok()?,
                hour[2..].parse::<i32>().ok()?,
            ),
            _ => return None,
        },
    };
    if h > 23 || m > 59 {
        return None;
    }
    let secs = (h * 3600 + m * 60) * if negative { -1 } else { 1 };
    FixedOffset::east_opt(secs)
}

//2023-05-31 00:22:10.894600Z
//06/Aug/2019
fn parse_date_2(data: &mut &str) -> WResult<NaiveDate> {
    let (_, d, _, m, _, y) =
        (multispace0, digit1, "/", month_patten, "/", digit1).parse_next(data)?;
    let _ = opt(literal(":")).parse_next(data)?;
    let day = parse_u32_digits(d).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let year = parse_i32_digits(y).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let month = month_to_u32(m).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })
}

fn parse_date_1(data: &mut &str) -> WResult<NaiveDate> {
    let sep = alt((literal("-"), literal("/")));
    let sep2 = alt((literal("-"), literal("/")));
    let (_, y, _, m_digit, _, d) = (
        multispace0,
        digit1,
        sep,
        digit1.try_map(str::parse::<u32>),
        sep2,
        digit1,
    )
        .parse_next(data)?;
    let year = parse_i32_digits(y).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let day = parse_u32_digits(d).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    NaiveDate::from_ymd_opt(year, m_digit, day).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })
}

//May 17 08:28:12
fn parse_date_4(data: &mut &str) -> WResult<NaiveDate> {
    let (_, m, _, d, _) =
        (multispace0, month_patten, multispace1, digit1, multispace1).parse_next(data)?;
    let year = chrono::Local::now().year();
    let day = parse_u32_digits(d).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let month = month_to_u32(m).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    NaiveDate::from_ymd_opt(year, month, day).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })
}

//May 15 2023
fn parse_date_3(data: &mut &str) -> WResult<NaiveDate> {
    let (m, _, d, _, y) =
        (month_patten, multispace1, digit1, multispace1, digit1).parse_next(data)?;
    let day = parse_u32_digits(d).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    let year = parse_u32_digits(y)
        .filter(|year| *year > 1970)
        .ok_or_else(|| {
            let cp = (*data).checkpoint();
            winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
                data,
                &cp,
                "time parse fail",
            ))
        })?;
    let month = month_to_u32(m).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })?;
    NaiveDate::from_ymd_opt(year as i32, month, day).ok_or_else(|| {
        let cp = (*data).checkpoint();
        winnow::error::ErrMode::Backtrack(wp_primitives::utils::context_error(
            data,
            &cp,
            "time parse fail",
        ))
    })
}

fn parse_i32_digits(digits: &str) -> Option<i32> {
    let value = parse_u32_digits(digits)?;
    i32::try_from(value).ok()
}

fn month_to_u32(month: &str) -> Option<u32> {
    match month {
        "Jan" => Some(1),
        "Feb" => Some(2),
        "Mar" => Some(3),
        "Apr" => Some(4),
        "May" => Some(5),
        "Jun" => Some(6),
        "Jul" => Some(7),
        "Aug" => Some(8),
        "Sep" => Some(9),
        "Oct" => Some(10),
        "Nov" => Some(11),
        "Dec" => Some(12),
        _ => None,
    }
}

//Sat Jun  3 20:17:21 2023
fn month_patten<'a>(input: &mut &'a str) -> WResult<&'a str> {
    dispatch!( peek(alpha1);
        "Jan" => alpha1,
        "Feb" => alpha1,
        "Mar" => alpha1,
        "Apr" => alpha1,
        "May" => alpha1,
        "Jun" => alpha1,
        "Jul" => alpha1,
        "Aug" => alpha1,
        "Sep" => alpha1,
        "Oct" => alpha1,
        "Nov" => alpha1,
        "Dec" => alpha1,
        _ => fail,
    )
    .parse_next(input)
}

#[derive(Default)]
pub struct TimeP {}
#[derive(Default)]
pub struct TimeISOP {}
#[derive(Default)]
pub struct TimeRFC3339 {}
#[derive(Default)]
pub struct TimeRFC2822 {}

impl PatternParser for TimeP {
    fn pattern_parse(
        &self,
        _e_id: u64,
        _fpu: &FieldEvalUnit,
        ups_sep: &crate::ast::WplSep,
        data: &mut &str,
        name: FNameStr,
        out: &mut Vec<DataField>,
    ) -> WResult<()> {
        let keep_fraction = !explicit_dot_separator(ups_sep);
        let time = alt((
            parse_rfc3339.context(StrContext::Label("<rfc3339>")),
            parse_rfc2822.context(StrContext::Label("<rfc2822>")),
            (|input: &mut &str| parse_timep_inner(input, keep_fraction))
                .context(StrContext::Label("parse_timep")),
        ))
        .context(ctx_desc("<time>"))
        .parse_next(data)?;
        out.push(DataField::from_time(name, time));
        Ok(())
    }

    fn patten_gen(
        &self,
        gnc: &mut GenChannel,
        f_conf: &crate::ast::WplField,
        g_conf: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        gen_time(gnc, f_conf, g_conf)
    }
}

impl PatternParser for TimeISOP {
    fn pattern_parse(
        &self,
        _e_id: u64,
        _fpu: &FieldEvalUnit,
        _: &crate::ast::WplSep,
        data: &mut &str,
        name: FNameStr,
        out: &mut Vec<DataField>,
    ) -> WResult<()> {
        let time = parse_rfc3339.parse_next(data)?;
        out.push(DataField::from_time(name, time));
        Ok(())
    }
    fn patten_gen(
        &self,
        gnc: &mut GenChannel,
        f_conf: &crate::ast::WplField,
        g_conf: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        gen_time(gnc, f_conf, g_conf)
    }
}
impl PatternParser for TimeRFC3339 {
    fn pattern_parse(
        &self,
        e_id: u64,
        fpu: &FieldEvalUnit,
        s: &crate::ast::WplSep,
        d: &mut &str,
        n: FNameStr,
        o: &mut Vec<DataField>,
    ) -> WResult<()> {
        TimeISOP {}.pattern_parse(e_id, fpu, s, d, n, o)
    }
    fn patten_gen(
        &self,
        g: &mut GenChannel,
        f: &crate::ast::WplField,
        c: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        gen_time(g, f, c)
    }
}
impl PatternParser for TimeRFC2822 {
    fn pattern_parse(
        &self,
        _e_id: u64,
        _: &FieldEvalUnit,
        _: &crate::ast::WplSep,
        data: &mut &str,
        name: FNameStr,
        out: &mut Vec<DataField>,
    ) -> WResult<()> {
        let time = parse_rfc2822.parse_next(data)?;
        out.push(DataField::from_time(name, time));
        Ok(())
    }
    fn patten_gen(
        &self,
        gnc: &mut GenChannel,
        f_conf: &crate::ast::WplField,
        g_conf: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        gen_time(gnc, f_conf, g_conf)
    }
}

fn explicit_dot_separator(sep: &WplSep) -> bool {
    sep.need_take_sep() && !sep.is_pattern() && sep.sep_str() == "."
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::WplSepT;

    #[test]
    fn parse_timep_preserves_fractional_seconds() {
        let mut input = "2026-01-17 18:38:51.468263000 [INFO]";
        let dt = parse_timep_inner(&mut input, true).expect("parse time with fraction");
        assert_eq!(
            dt.naive(),
            NaiveDate::from_ymd_opt(2026, 1, 17)
                .unwrap()
                .and_hms_nano_opt(18, 38, 51, 468_263_000)
                .unwrap()
        );
        assert_eq!(dt.offset(), None);
        assert_eq!(input, " [INFO]");
    }

    #[test]
    fn parse_timep_keeps_legacy_dot_split_when_separator_is_explicit_dot() {
        let mut input = "2026-01-17 18:38:51.468263000 [INFO]";
        let dt = parse_timep_inner(
            &mut input,
            !explicit_dot_separator(&WplSepT::field_sep(".")),
        )
        .expect("parse time without fraction when split by dot");
        assert_eq!(
            dt.naive(),
            NaiveDate::from_ymd_opt(2026, 1, 17)
                .unwrap()
                .and_hms_opt(18, 38, 51)
                .unwrap()
        );
        assert_eq!(dt.offset(), None);
        assert_eq!(input, ".468263000 [INFO]");
    }

    #[test]
    fn parse_timep_captures_zone_offsets() {
        let utc = FixedOffset::east_opt(0).unwrap();

        let mut input = "2023-05-31 00:22:10.894600Z tail";
        let dt = parse_timep_inner(&mut input, true).expect("parse Z");
        assert_eq!(dt.offset(), Some(utc));
        assert_eq!(input, " tail");

        let mut input = "2026-11-27 14:04:00+08:00 rest";
        let dt = parse_timep_inner(&mut input, true).expect("parse +08:00");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(8 * 3600).unwrap()));
        assert_eq!(input, " rest");

        let mut input = "2026-11-27 14:04:00 -0500 rest";
        let dt = parse_timep_inner(&mut input, true).expect("parse -0500");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(-5 * 3600).unwrap()));
        assert_eq!(input, " rest");
    }

    #[test]
    fn rfc2822_zone_names_resolve_to_offsets() {
        let mut input = "Fri, 27 Nov 2026 14:04:00 GMT";
        let dt = parse_rfc2822(&mut input).expect("parse GMT");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(0).unwrap()));

        let mut input = "Fri, 09 Aug 2013 23:54:35 EST";
        let dt = parse_rfc2822(&mut input).expect("parse EST");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(-5 * 3600).unwrap()));
    }

    #[test]
    fn rfc3339_keeps_its_offset() {
        let mut input = "2026-11-27T14:04:00.819+08:00";
        let dt = parse_rfc3339(&mut input).expect("parse rfc3339");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(8 * 3600).unwrap()));

        let mut input = "2026-11-27T14:04:00Z";
        let dt = parse_rfc3339(&mut input).expect("parse rfc3339 utc");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(0).unwrap()));
    }

    #[test]
    fn parse_timep_invalid_zone_leaves_offset_unknown() {
        let mut input = "2026-11-27 14:04:00 +2400 rest";
        let dt = parse_timep_inner(&mut input, true).expect("parse");
        assert_eq!(dt.offset(), None);
        // 非法 zone 整段回滚，不在时间后偷吃字节
        assert_eq!(input, " +2400 rest");
    }

    #[test]
    fn parse_timep_accepts_half_hour_and_extra_spaces() {
        let mut input = "2026-11-27 14:04:00   +05:30 rest";
        let dt = parse_timep_inner(&mut input, true).expect("parse");
        assert_eq!(
            dt.offset(),
            Some(FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap())
        );
        assert_eq!(input, " rest");
    }

    #[test]
    fn rfc3339_utc_suffix_and_minus_zero() {
        // chrono 的 relaxed RFC3339 接受 `UTC`
        let mut input = "2026-11-27 14:04:00 UTC";
        let dt = parse_rfc3339(&mut input).expect("parse UTC");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(0).unwrap()));
        assert_eq!(input, "");

        // `-00:00` 在 RFC3339 里表示「偏移未知」，但项目约定按字面量落成 +00:00：
        // 「未知」只由原文没有偏移表达（offset = None）
        let mut input = "2026-11-27T14:04:00-00:00";
        let dt = parse_rfc3339(&mut input).expect("parse -00:00");
        assert_eq!(dt.offset(), Some(FixedOffset::east_opt(0).unwrap()));
    }
}
