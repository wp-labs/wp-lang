#[cfg(test)]
mod tests {
    use crate::eval::runtime::vm_unit::WplEvaluator;
    use crate::parser::parse_code::wpl_express;
    use orion_error::dev::testing::TestAssert;
    use wp_model_core::model::Value;
    use wp_model_core::raw::RawData;
    use wp_primitives::Parser;

    #[test]
    fn test_err_1() {
        let rule = r#"(ip,_,_,time<[,]>)"#;
        let data = r#"192.168.1 - - [06/Aug/2019:12:12:19 +0800] "#;
        report_err(rule, data);

        let rule = r#"(ip,_,_,time<[,]>)"#;
        let data = r#"localhos - - [06/Aug/2019:12:12:19 +0800] "#;
        report_err(rule, data);

        let rule = r#"(ip,_,_,time<[,]>)"#;
        let data = r#"localhost - - [06/Ast/2019:12:12:19 +0800] "#;
        report_err(rule, data);
    }
    #[test]
    fn test_err_2() {
        let rule = r#"(ip,_,_,time<[,]>)\,"#;
        let data = r#"localhost - - [06/Ast/2019:12:12:19 +0800] "#;
        report_err(rule, data);
        let rule = r#"(ip,_,_,time<[,]>)"#;
        let data = r#"localhost - - 06/Ast/2019:12:12:19 +0800] "#;
        report_err(rule, data);

        let data = r#"localhost - - [06/Ast/2019:12:12:19 +0800 "#;
        report_err(rule, data);

        let data = r#"localhost - - "[06/Ast/2019:12:12:19 +0800] "#;
        report_err(rule, data);
    }
    #[test]
    fn test_alt_err() {
        let rule = r#"alt(ip,digit)"#;
        let data = r#"hello"#;
        report_err(rule, data);
    }

    #[test]
    fn test_suc_1() {
        let rule = r#"(kv(time<[,]>@curr))"#;
        let data = r#"curr: [06/Ast/2019:12:12:19 +0800] "#;
        assert_suc(rule, data);
    }
    #[test]
    fn test_json_symbol_miss() {
        let rule = r#"(json(symbol(boy2)@key)) "#;
        let data = r#"{"key":  "boy"}"#;
        report_err(rule, data);
    }
    #[test]
    fn test_suc_2() {
        let data = r#" "聊城市", 36.4837, 115.983, 3733321295, 3733321295"#;
        let rule =
            r#"(chars:city_name",float:latitude,float:longitude,digit:ip_beg,digit:ip_end)\,"#;
        assert_suc(rule, data);
    }

    #[test]
    fn test_peek_symbol_suc_1() {
        let rule = r#"(peek_symbol(curr),kv(time<[,]>@curr))"#;
        let data = r#"curr: [06/Ast/2019:12:12:19 +0800] "#;
        assert_suc(rule, data);
    }

    #[test]
    fn test_peek_symbol_suc_2() {
        let rule = r#"(peek_symbol({"sys": "unix"),json)"#;
        let data = r#"{"sys": "unix" ,"key":  "hello boy"}"#;
        assert_suc(rule, data);
    }

    #[test]
    fn test_exact_json_suc_1() {
        let rule = r#"(exact_json(@sys,@key))"#;
        let data = r#"{"sys": "unix" ,"key":  "hello boy"}"#;
        assert_suc(rule, data);
    }
    #[test]
    fn test_exact_json_err() {
        let rule = r#"(exact_json(@sys))"#;
        let data = r#"{"sys": "unix" ,"key":  "hello boy"}"#;
        report_err(rule, data);
    }

    #[test]
    fn test_suc_5() {
        let rule = r#"(kv(time@fist_time),kv(time@last_time),kv)"#;
        let data = r#"fist_time=2023-10-11 11:30:26 last_time=2023-10-11 11:30:26 tally=1"#;
        assert_suc(rule, data);
    }
    #[test]
    fn test_err_peek_symbol() {
        let rule = r#"(peek_symbol({"sys":"unix"),json)"#;
        let data = r#"{"sys": "unix" ,"key":  "hello boy"}"#;
        report_err(rule, data);
    }

    #[test]
    fn test_wparse_log_rule_parses_first_line() {
        let rule = include_str!("../../examples/wpl-check/log_line/rule.wpl");
        let data = include_str!("../../examples/wpl-check/log_line/sample.txt").trim_end();
        let ppl = WplEvaluator::from_code(rule).assert();
        let (record, residue) = ppl.proc(0, data, 0).assert();

        assert_eq!(residue, "");

        let level = record.field("level").and_then(|f| match f.get_value() {
            Value::Chars(s) => Some(s.clone()),
            _ => None,
        });
        let target = record.field("target").and_then(|f| match f.get_value() {
            Value::Chars(s) => Some(s.clone()),
            _ => None,
        });
        let content = record.field("content").and_then(|f| match f.get_value() {
            Value::Chars(s) => Some(s.clone()),
            _ => None,
        });

        assert_eq!(level.as_deref(), Some("INFO"));
        assert_eq!(target.as_deref(), Some("ctrl"));
        assert_eq!(
            content.as_deref(),
            Some("log conf: level: warn,ctrl=info,dfx=info,data=info")
        );
        assert!(matches!(
            record.field("time").map(|f| f.get_value()),
            Some(Value::Time(_))
        ));
    }

    #[test]
    fn test_time_clf_keeps_offset_from_issue_383() {
        use chrono::FixedOffset;

        let rule = r#"rule t { (time/clf:log_time<[,]>, _) }"#;
        let ppl = WplEvaluator::from_code(rule).assert();

        let (east8, _) = ppl.proc(0, "[27/Nov/2026:14:04:00 +0800] tail", 0).assert();
        let (utc, _) = ppl.proc(0, "[27/Nov/2026:14:04:00 +0000] tail", 0).assert();

        let Value::Time(east8) = east8.field("log_time").expect("log_time").get_value() else {
            panic!("log_time should be Time")
        };
        let Value::Time(utc) = utc.field("log_time").expect("log_time").get_value() else {
            panic!("log_time should be Time")
        };

        // 同一墙钟，偏移不同
        assert_eq!(east8.naive(), utc.naive());
        assert_eq!(
            east8.offset(),
            Some(FixedOffset::east_opt(8 * 3600).unwrap())
        );
        assert_eq!(utc.offset(), Some(FixedOffset::east_opt(0).unwrap()));
        // 两个瞬间相差 8 小时（修复前两者相等）
        assert_eq!(east8.unix_millis(), Some(1_795_759_440_000));
        assert_eq!(utc.unix_millis(), Some(1_795_788_240_000));
    }

    #[test]
    fn test_time_clf_without_offset_stays_naive() {
        let rule = r#"rule t { (time/clf:log_time<[,]>, _) }"#;
        let ppl = WplEvaluator::from_code(rule).assert();
        let (record, _) = ppl.proc(0, "[27/Nov/2026:14:04:00] tail", 0).assert();

        let Value::Time(dt) = record.field("log_time").expect("log_time").get_value() else {
            panic!("log_time should be Time")
        };
        assert_eq!(dt.offset(), None);
        assert_eq!(dt.unix_millis(), None);
    }

    #[test]
    fn test_time_iso_keeps_offset_through_parser() {
        let rule = r#"rule t { (time:log_time, _) }"#;
        let ppl = WplEvaluator::from_code(rule).assert();
        let (record, _) = ppl.proc(0, "2026-11-27T14:04:00+08:00 tail", 0).assert();

        let Value::Time(dt) = record.field("log_time").expect("log_time").get_value() else {
            panic!("log_time should be Time")
        };
        assert_eq!(dt.naive().to_string(), "2026-11-27 14:04:00");
        assert_eq!(dt.unix_millis(), Some(1_795_759_440_000));
    }

    fn report_err(rule: &str, data: &str) {
        let express = wpl_express.parse(rule).assert();
        let ppl = WplEvaluator::from(&express, None).assert();
        let raw = RawData::from_string(data.to_string());
        let result = ppl.proc(0, raw, 0);

        if let Err(e) = result {
            println!("-----");
            println!("{}", e);
        }
    }

    fn assert_suc(rule: &str, data: &str) {
        let express = wpl_express.parse(rule).assert();
        let ppl = WplEvaluator::from(&express, None).assert();
        let raw = RawData::from_string(data.to_string());
        let result = ppl.proc(0, raw, 0);

        match result {
            Ok((o, _)) => {
                println!("{}", o);
            }
            Err(e) => {
                println!("-----");
                println!("{}", e);
                panic!("proc fail!");
            }
        }
    }
}
