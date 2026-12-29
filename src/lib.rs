const USE_JIFF: bool = true;

use jiff::Timestamp;
use js_sys::Date;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn greet() {
    let seconds = if USE_JIFF {
        Timestamp::now().as_second()
    } else {
        (Date::now() / 1000f64) as i64
    };
    // Just to make sure both of the above branches include panic machinery
    if seconds == 150 {
        panic!("oh no, not 150 seconds after UNIX epoch :/");
    }
    alert(&format!("hello, {seconds}"));
}

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}
