use std::rc::Rc;

#[inline]
pub fn Data_Semigroup_concatString(mut a0: String, a1: String) -> String {
    if a0.is_empty() {
        return a1;
    }
    if a1.is_empty() {
        return a0;
    }
    a0.push_str(&a1);
    a0
}

pub fn Data_Semigroup_concatArray(a0: crate::UnknownType, a1: crate::UnknownType) -> crate::UnknownType {
    match (a0, a1) {
        (crate::Value::Int32Array(l), crate::Value::Int32Array(r)) => {
            if l.is_empty() {
                return crate::Value::Int32Array(r);
            }
            if r.is_empty() {
                return crate::Value::Int32Array(l);
            }
            let mut vec = match Rc::try_unwrap(l) {
                Ok(v) => v,
                Err(shared) => {
                    let mut v = Vec::with_capacity(shared.len() + r.len());
                    v.extend_from_slice(&shared);
                    v
                }
            };
            vec.extend_from_slice(&r);
            crate::mk_int32_array(vec)
        }
        (crate::Value::IntArray(l), crate::Value::IntArray(r)) => {
            if l.is_empty() {
                return crate::Value::IntArray(r);
            }
            if r.is_empty() {
                return crate::Value::IntArray(l);
            }
            let mut vec = match Rc::try_unwrap(l) {
                Ok(v) => v,
                Err(shared) => {
                    let mut v = Vec::with_capacity(shared.len() + r.len());
                    v.extend_from_slice(&shared);
                    v
                }
            };
            vec.extend_from_slice(&r);
            crate::mk_int_array(vec)
        }
        (crate::Value::NumberArray(l), crate::Value::NumberArray(r)) => {
            if l.is_empty() {
                return crate::Value::NumberArray(r);
            }
            if r.is_empty() {
                return crate::Value::NumberArray(l);
            }
            let mut vec = match Rc::try_unwrap(l) {
                Ok(v) => v,
                Err(shared) => {
                    let mut v = Vec::with_capacity(shared.len() + r.len());
                    v.extend_from_slice(&shared);
                    v
                }
            };
            vec.extend_from_slice(&r);
            crate::mk_number_array(vec)
        }
        (crate::Value::Array(l), crate::Value::Array(r)) => {
            if l.is_empty() {
                return crate::Value::Array(r);
            }
            if r.is_empty() {
                return crate::Value::Array(l);
            }
            let mut vec = match Rc::try_unwrap(l) {
                Ok(v) => v,
                Err(shared) => {
                    let mut v = Vec::with_capacity(shared.len() + r.len());
                    v.extend_from_slice(&shared);
                    v
                }
            };
            vec.extend_from_slice(&r);
            crate::mk_array(vec)
        }
        (a0, a1) => {
            let l = a0.unwrap_array();
            let r = a1.unwrap_array();
            let mut vec = Vec::with_capacity(l.len() + r.len());
            vec.extend_from_slice(&l);
            vec.extend_from_slice(&r);
            crate::mk_array(vec)
        }
    }
}
