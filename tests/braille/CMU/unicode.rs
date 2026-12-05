// CMU braille Unicode full-range coverage tests.
use crate::common::*;
use anyhow::Result;

#[test]
fn unicode_full_special_constants() -> Result<()> {
    let expr = r#"<math><mi>ⅆⅇⅈ</mi></math>"#;
    test_braille("CMU", expr, "⠙⠑⠊")?;
    return Ok(())
}

#[test]
fn italic_h_planck() -> Result<()> {
    // LaTeX writes an italic h as U+210E (ℎ), not in the 𝑎-𝑧 block
    let expr = "<math><mi>ℎ</mi><mo>=</mo><mi>𝑔</mi></math>";
    test_braille("CMU", expr, "⠓⠶⠛")?;
    return Ok(());
}
