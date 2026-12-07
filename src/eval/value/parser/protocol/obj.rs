use super::super::prelude::*;
use crate::eval::runtime::field::FieldEvalUnit;
use crate::eval::value::parse_def::PatternParser;
use crate::eval::value::parser::protocol::json_impl::JsonProc;
use serde::Deserialize;
use serde_json::{Deserializer, Value};
use std::io::Cursor;
use wp_model_core::model::{DataField, FNameStr};

/// `obj` 类型：把输入文本整体解析成一个 JSON 对象，收成一个 `Obj` 字段。
///
/// 主要用于 `json(obj@<path>, ...)` / `exact_json(obj@<path>, ...)` 中标记
/// “该路径整体作为对象收取”，避免把嵌套 JSON 展平成 `<path>/<key>` 叶子字段。
#[derive(Default)]
pub struct ObjP {}

impl PatternParser for ObjP {
    fn pattern_parse<'a>(
        &self,
        _e_id: u64,
        _fpu: &FieldEvalUnit,
        _ups_sep: &WplSep,
        data: &mut &str,
        name: FNameStr,
        out: &mut Vec<DataField>,
    ) -> ModalResult<()> {
        multispace0.parse_next(data)?;
        let mut cursor = Cursor::new(data.as_bytes());
        let mut deserializer = Deserializer::from_reader(&mut cursor);
        if let Ok(value) = Value::deserialize(&mut deserializer)
            && let Some(obj) = JsonProc::value_to_object(&value)
        {
            let json_end = cursor.position() as usize;
            out.push(DataField::from_obj(name, obj));
            let (_, remaining_text) = data.split_at(json_end);
            *data = remaining_text;
            return Ok(());
        }
        fail.parse_next(data)
    }

    fn patten_gen(
        &self,
        _gen: &mut GenChannel,
        _f_conf: &WplField,
        _g_conf: Option<&FieldGenConf>,
    ) -> WplCodeResult<DataField> {
        unimplemented!("obj generate")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::value::test_utils::ParserTUnit;
    use crate::parser::error::WplCodeResult;
    use orion_error::dev::testing::TestAssert;
    use wp_model_core::model::{DataRecord, DataType, Value};

    #[test]
    fn test_obj_parse_whole_json() -> WplCodeResult<()> {
        let mut data = r#"{"a":1,"nested":{"b":2},"arr":[1,2]}"#;
        let conf = WplField::try_parse("obj").assert();
        let fields = ParserTUnit::new(ObjP::default(), conf)
            .verify_parse_suc(&mut data)
            .assert();
        let tdc = DataRecord::from(fields);
        let obj = tdc.field("obj").expect("obj field").as_field();
        assert_eq!(obj.get_meta(), &DataType::Obj);
        let Value::Obj(obj) = obj.get_value() else {
            panic!("obj should be Value::Obj");
        };
        assert!(obj.get("nested").is_some());
        assert!(obj.get("arr").is_some());
        assert!(data.is_empty());
        Ok(())
    }
}
