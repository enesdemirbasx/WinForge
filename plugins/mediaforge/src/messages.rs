//! Short text helper for the window and the job summaries. MediaForge ships Russian, English, Turkish and
//! Traditional Chinese strings; other languages see English.
#[macro_export]
macro_rules! m {
    ($ru:expr, $en:expr, tr: $tr:expr, tw: $tw:expr $(,)?) => {{
        match winforge_common::lang!() {
            winforge_common::Lang::Tr => $tr,
            winforge_common::Lang::ZhTw => $tw,
            winforge_common::Lang::Ru => $ru,
            _ => $en,
        }
    }};
}
