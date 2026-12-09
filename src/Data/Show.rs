// FFI implementation for Data.Show in Rust

#[inline]
pub fn Data_Show_showStringImpl(s: String) -> String {
    let mut output = String::new();
    purust_core::purust_show_string_into(&mut output, &s);
    output
}

#[inline]
pub fn Data_Show_showIntImpl(a0: i64) -> String {
    let mut output = String::with_capacity(20);
    purust_core::purust_show_int_into(&mut output, a0);
    output
}

#[inline]
pub fn Data_Show_showNumberImpl(a0: f64) -> String {
    let mut output = String::with_capacity(24);
    purust_core::purust_show_number_into(&mut output, a0);
    output
}

#[inline]
pub fn Data_Show_showCharImpl(character: char) -> String {
    let mut output = String::with_capacity(8);
    purust_core::purust_show_char_into(&mut output, character);
    output
}

pub fn Data_Show_showArrayImpl(f: purust_core::Func1<crate::UnknownType, String>, a0: crate::UnknownType) -> String {
    let len = a0.array_len();
    let mut s = String::with_capacity(len.saturating_mul(4).saturating_add(2));
    s.push('[');
    match purust_core::IntItems::from(&a0) {
        purust_core::IntItems::Ints32(ints) => {
            for (i, &x) in ints.iter().enumerate() {
                if i > 0 { s.push(','); }
                s.push_str(&f(crate::Value::Int(x as i64)));
            }
        }
        purust_core::IntItems::Ints(ints) => {
            for (i, &x) in ints.iter().enumerate() {
                if i > 0 { s.push(','); }
                s.push_str(&f(crate::Value::Int(x)));
            }
        }
        purust_core::IntItems::Numbers(nums) => {
            for (i, &x) in nums.iter().enumerate() {
                if i > 0 { s.push(','); }
                s.push_str(&f(crate::Value::Number(x)));
            }
        }
        purust_core::IntItems::Boxed(vals) => {
            for (i, x) in vals.iter().enumerate() {
                if i > 0 { s.push(','); }
                s.push_str(&f(x.clone()));
            }
        }
        purust_core::IntItems::Native(_) => {
            for (i, x) in a0.array_iter().enumerate() {
                if i > 0 { s.push(','); }
                s.push_str(&f(x));
            }
        }
    }
    s.push(']');
    s
}
