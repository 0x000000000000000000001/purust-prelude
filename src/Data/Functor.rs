#[inline]
pub fn Data_Functor_arrayMap(f: purust_core::Func1<crate::UnknownType, crate::UnknownType>, arr: crate::UnknownType) -> crate::UnknownType {
    match purust_core::IntItems::from(&arr) {
        purust_core::IntItems::Ints32(values) => {
            let mut result = Vec::with_capacity(values.len());
            for &v in values.iter() {
                result.push(f(crate::Value::Int(v as i64)));
            }
            crate::mk_array(result)
        }
        purust_core::IntItems::Ints(values) => {
            let mut result = Vec::with_capacity(values.len());
            for &v in values.iter() {
                result.push(f(crate::Value::Int(v)));
            }
            crate::mk_array(result)
        }
        purust_core::IntItems::Numbers(values) => {
            let mut result = Vec::with_capacity(values.len());
            for &v in values.iter() {
                result.push(f(crate::Value::Number(v)));
            }
            crate::mk_array(result)
        }
        purust_core::IntItems::Boxed(values) => {
            let mut result = Vec::with_capacity(values.len());
            for item in values.iter() {
                result.push(f(item.clone()));
            }
            crate::mk_array(result)
        }
        purust_core::IntItems::Native(_) => {
            let mut result = Vec::with_capacity(arr.array_len());
            for item in arr.array_iter() {
                result.push(f(item));
            }
            crate::mk_array(result)
        }
    }
}
