use super::common::fast_apache_dt;
use crate::eval::runtime::field::FieldEvalUnit;
use crate::eval::value::parse_def::PatternParser;
use crate::generator::{FieldGenConf, GenChannel};
use crate::parser::error::WplCodeResult;
use winnow::stream::Stream as _;
use wp_model_core::model::DataField;
use wp_model_core::model::FNameStr;

#[derive(Default)]
pub struct TimeCLF {}

impl PatternParser for TimeCLF {
    fn pattern_parse(
        &self,
        _e_id: u64,
        _: &FieldEvalUnit,
        _: &crate::ast::WplSep,
        data: &mut &str,
        name: FNameStr,
        out: &mut Vec<DataField>,
    ) -> wp_primitives::WResult<()> {
        // Avoid explicit deref; pass through and let auto-deref handle coercions
        if let Some((consumed, ndt)) = fast_apache_dt(data) {
            *data = &data[consumed..];
            out.push(DataField::from_time(name, ndt));
            return Ok(());
        }
        let cp = (*data).checkpoint();
        Err(winnow::error::ErrMode::Backtrack(
            wp_primitives::utils::context_error(data, &cp, "<time/clf> parse failed"),
        ))
    }
    fn patten_gen(
        &self,
        gnc: &mut GenChannel,
        f_conf: &crate::ast::WplField,
        g_conf: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        super::gen_time(gnc, f_conf, g_conf)
    }
}

#[cfg(test)]
mod tests {
    use super::fast_apache_dt;
    use chrono::{FixedOffset, NaiveDate};

    fn east(hours: i32) -> FixedOffset {
        FixedOffset::east_opt(hours * 3600).expect("valid offset")
    }

    #[test]
    fn test_fast_apache_plain() {
        let s = "06/Aug/2019:12:12:19 +0800 rest";
        let (consumed, dt) = fast_apache_dt(s).expect("parse");
        assert_eq!(dt.date(), NaiveDate::from_ymd_opt(2019, 8, 6).unwrap());
        assert_eq!(dt.offset(), Some(east(8)));
        assert!(s[consumed..].starts_with(" rest"));
    }

    #[test]
    fn test_fast_apache_bracketed() {
        let s = "[06/Aug/2019:12:12:19 +0800] tail";
        let (consumed, dt) = fast_apache_dt(s).expect("parse");
        assert_eq!(dt.date(), NaiveDate::from_ymd_opt(2019, 8, 6).unwrap());
        assert_eq!(dt.offset(), Some(east(8)));
        assert!(s[consumed..].starts_with(" tail"));
    }

    #[test]
    fn test_fast_apache_utc_and_negative_offsets() {
        let (_, dt) = fast_apache_dt("06/Aug/2019:12:12:19 +0000").expect("parse");
        assert_eq!(dt.offset(), Some(east(0)));

        let (_, dt) = fast_apache_dt("06/Aug/2019:12:12:19 -0500").expect("parse");
        assert_eq!(dt.offset(), Some(east(-5)));

        // 带冒号写法（部分代理/网关会这么写）
        let (_, dt) = fast_apache_dt("06/Aug/2019:12:12:19 +08:00").expect("parse");
        assert_eq!(dt.offset(), Some(east(8)));
    }

    #[test]
    fn test_fast_apache_without_offset_stays_naive() {
        let (_, dt) = fast_apache_dt("06/Aug/2019:12:12:19").expect("parse");
        assert_eq!(dt.offset(), None);
    }

    #[test]
    fn test_fast_apache_same_wall_clock_two_offsets() {
        // issue #383：同一墙钟、两种合法偏移必须是两个瞬间
        let (_, east8) = fast_apache_dt("[27/Nov/2026:14:04:00 +0800]").expect("parse");
        let (_, utc) = fast_apache_dt("[27/Nov/2026:14:04:00 +0000]").expect("parse");
        assert_eq!(east8.naive(), utc.naive());
        assert_ne!(east8.offset(), utc.offset());
        assert_eq!(east8.unix_millis(), Some(1_795_759_440_000));
        assert_eq!(utc.unix_millis(), Some(1_795_788_240_000));
    }

    #[test]
    fn test_fast_apache_invalid() {
        assert!(fast_apache_dt("06-08-2019 12:12:19").is_none());
    }

    #[test]
    fn test_fast_apache_half_hour_offset() {
        let (_, dt) = fast_apache_dt("[27/Nov/2026:14:04:00 +0530]").expect("parse");
        assert_eq!(
            dt.offset(),
            Some(FixedOffset::east_opt(5 * 3600 + 30 * 60).unwrap())
        );
    }

    #[test]
    fn test_fast_apache_without_zone_is_naive() {
        let s = "[27/Nov/2026:14:04:00] tail";
        let (consumed, dt) = fast_apache_dt(s).expect("parse");
        assert_eq!(dt.offset(), None);
        assert_eq!(&s[consumed..], " tail");
    }

    #[test]
    fn test_fast_apache_malformed_zone_falls_back_to_naive() {
        let s = "[27/Nov/2026:14:04:00 +9999] tail";
        let (consumed, dt) = fast_apache_dt(s).expect("parse");
        assert_eq!(dt.offset(), None);
        assert_eq!(&s[consumed..], " tail");
    }
}
