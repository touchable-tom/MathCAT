// These are additional Nemeth tests from other sources, mainly from bugs/issues
use crate::common::*;
use anyhow::{Context, Result};


#[test]
fn not_number_space_blocks() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>123</mn><mtext>&nbsp;&#x2063;</mtext><mn>456</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠆⠒⠀⠼⠲⠢⠖")?;
    return Ok(());

}

#[test]
fn space_between_digits() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>1</mn><mtext>&#x00a0;</mtext><mn>3</mn><mtext>&#x00a0;</mtext><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    return Ok(());

}

#[test]
fn space_hack_between_digits() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/144
    let expr = "<math><mn>1</mn><mtext>&#x00a0;&#x2063;</mtext><mn>3</mn><mtext>&#x00a0;&#x2063;</mtext><mn>5</mn></math>";
    test_braille("Nemeth", expr, "⠼⠂⠀⠼⠒⠀⠼⠢")?;
    return Ok(());

}

#[test]
fn tilde_prefix_bug_244() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/244
    let expr = "<math> <mo>~</mo> <mi>p</mi> </math>";
    test_braille("Nemeth", expr, "⠈⠱⠏")?;
    return Ok(());

}

#[test]
fn double_struck_bug_334() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/334 -- double struck was problem (⠼ was missing); test all of the scripted numbers here
    let expr = "<math><mn>𝟙</mn><mo>,</mo><mn>𝟐</mn><mo>,</mo><mn>𝟯</mn><mo>,</mo><mn>𝟺</mn></math>";
    test_braille("Nemeth", expr, "⠠⠸⠼⠂⠠⠀⠸⠼⠆⠠⠀⠠⠨⠸⠼⠒⠠⠀⠼⠲")?;
    return Ok(());

}

#[test]
fn extra_indicators_bug_343() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/343 -- extra indicators before baseline indicator due to -x^2, not there for x^2
    let expr = "<math xmlns='http://www.w3.org/1998/Math/MathML'>
                        <mrow>
                        <msup>
                            <mi>e</mi>
                            <mrow>
                            <mo>-</mo>
                            <msup>
                                <mi>x</mi>
                                <mn>2</mn>
                            </msup>
                            </mrow>
                        </msup>
                        <mo>+</mo>
                        <msub>
                            <mi>C</mi>
                            <mn>1</mn>
                        </msub>
                        </mrow>
                    </math>";
    test_braille("Nemeth", expr, "⠑⠘⠤⠭⠘⠘⠆⠐⠬⠠⠉⠂")?;
    return Ok(());

}


#[test]
fn find_baseline_indicator_bug_364() -> Result<()> {
    // https://github.com/daisy/MathCAT/issues/364
    let expr = r#" <math id='id-0'>
        <mrow data-changed='added' id='id-1'>
            <mi id='id-2'>π</mi>
            <mo id='id-3'>&#x2062;</mo>
            <msup id='id-4'>
                <mi id='id-5'>r</mi>
                <mn id='id-6'>2</mn>
            </msup>
        </mrow>
    </math>"#;
    test_braille_nav_position("Nemeth", expr, 4, "id-6", 0)?;
    return Ok(());
}

#[test]
fn no_omission_for_spaces_at_start_or_end_single() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#" <math><mtext> </mtext><mtext> </mtext><mi>x</mi><mtext> </mtext><mtext> </mtext></math>"#;
    test_braille("Nemeth", expr, "⠰⠭")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_at_start() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math><mtext> </mtext><mtext> </mtext><mn>2</mn><mo>+</mo><mi>x</mi></math>"#;
    test_braille("Nemeth", expr, "⠼⠆⠬⠭")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_at_end() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>9</mn>
                        <mtext> </mtext><mtext> </mtext><mtext> </mtext><mtext> </mtext><mtext> </mtext></math>"#;
    test_braille("Nemeth", expr, "⠭⠘⠆⠐⠬⠔")?;
    return Ok(());

}

#[test]
fn no_omission_for_spaces_in_middle() -> Result<()> {
    // http://github.com/TalkingCatSW/MathCAT/issues/468
    let expr = r#"<math xmlns="http://www.w3.org/1998/Math/MathML" display="block">
        <mstyle displaystyle="true" scriptlevel="0">
            <mfrac>
            <mn>1</mn>
            <mn>2</mn>
            </mfrac>
        </mstyle>
        <mo stretchy="false">(</mo>
        <mi>p</mi>
        <mo>+</mo>
        <mi>q</mi>
        <mo stretchy="false">)</mo>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>or</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mtext>&#xA0;</mtext>
        <mstyle displaystyle="true" scriptlevel="0">
            <mfrac>
            <mrow>
                <mi>p</mi>
                <mo>+</mo>
                <mi>q</mi>
            </mrow>
            <mn>2</mn>
            </mfrac>
        </mstyle>
    </math>"#;
    test_braille("Nemeth", expr, "⠹⠂⠌⠆⠼⠷⠏⠬⠟⠾⠀⠕⠗⠀⠹⠏⠬⠟⠌⠆⠼")?;
    return Ok(());

}

#[test]
fn dots() -> Result<()> {
  let expr = "<math>
         <mover><mi>x</mi><mo>.</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>..</mo></mover><mo>+</mo>
         <mover><mi>x</mi><mo>...</mo></mover>
    </math>";
    test_braille("Nemeth",expr, "⠐⠭⠣⠡⠻⠬⠐⠭⠣⠡⠡⠻⠬⠐⠭⠣⠡⠡⠡⠻")?;
  return Ok(());
}

#[test]
fn styled_greek_capitals_bug_1016() -> Result<()> {
    // Unicode places capital theta symbol (ϴ) between rho and sigma in all five styled alphabets.
    // Omitting its cell shifts sigma through psi and drops omega.
    let letter_cells = "⠁⠃⠛⠙⠑⠵⠱⠹⠊⠅⠇⠍⠝⠭⠕⠏⠗⠹⠎⠞⠥⠋⠯⠽⠺";
    for (capitals, typeface) in [
        ('𝚨'..='𝛀', "⠸"),    // bold
        ('𝛢'..='𝛺', ""),     // italic
        ('𝜜'..='𝜴', "⠸"),    // bold italic
        ('𝝖'..='𝝮', "⠠⠨⠸"),  // sans-serif bold
        ('𝞐'..='𝞨', "⠠⠨⠸"),  // sans-serif bold italic
    ] {
        for (capital, cell) in capitals.zip(letter_cells.chars()) {
            let mathml = format!("<math><mi>{capital}</mi></math>");
            let expected = format!("{typeface}⠨⠠{cell}");
            test_braille("Nemeth", &mathml, &expected)
                .with_context(|| format!("styled Greek capital {capital} (U+{:04X})", u32::from(capital)))?;
        }
    }
    return Ok(());
}

#[test]
fn letter_in_contact_with_both_grouping_signs() -> Result<()> {
    // Nemeth 6.4.8: facing grouping signs identify the enclosed single letter.
    test_braille("Nemeth", "<math><mo>(</mo><mi>v</mi><mo>)</mo></math>", "⠷⠧⠾")?;
    test_braille("Nemeth", "<math><mfenced open='[' close=']'><mi>V</mi></mfenced></math>", "⠈⠷⠠⠧⠈⠾")?;
    // 6.4.9: a single grouping sign leaves the ordinary letter-indicator rule in effect.
    test_braille("Nemeth", "<math><mo>(</mo><mi>v</mi></math>", "⠷⠰⠧")?;
    return test_braille("Nemeth", "<math><mi>v</mi><mo>)</mo></math>", "⠰⠧⠾");
}

#[test]
fn repeated_unicode_prime_triple() -> Result<()> {
    // Three prime marks following a letter each occupy one dot-3 cell.
    test_braille("Nemeth", "<math><msup><mi>v</mi><mo>‴</mo></msup></math>", "⠧⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn repeated_unicode_prime_quadruple() -> Result<()> {
    // A single quadruple-prime character represents four unspaced primes.
    test_braille("Nemeth", "<math><msup><mi>v</mi><mo>⁗</mo></msup></math>", "⠧⠄⠄⠄⠄")?;
    return Ok(());
}

#[test]
fn mathematical_modifier_dots_above() -> Result<()> {
    // A two-dot modifier on one letter uses both dots within the modifier.
    test_braille("Nemeth", "<math><mover><mi>v</mi><mo>&#xA8;</mo></mover></math>", "⠐⠧⠣⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn mathematical_modifier_dots_below() -> Result<()> {
    // A combining diaeresis in the under slot is the corresponding lower modifier.
    test_braille("Nemeth", "<math><munder><mi>v</mi><mo>&#x308;</mo></munder></math>", "⠐⠧⠩⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn mathematical_modifier_dots_higher_counts() -> Result<()> {
    // Three and four dots still belong to the same modifier slot.
    test_braille("Nemeth", "<math><mover><mi>v</mi><mo>&#x20DB;</mo></mover></math>", "⠐⠧⠣⠡⠡⠡⠻")?;
    test_braille("Nemeth", "<math><mover><mi>v</mi><mo>&#x20DC;</mo></mover></math>", "⠐⠧⠣⠡⠡⠡⠡⠻")?;
    return Ok(());
}

#[test]
fn mathematical_modifier_caron() -> Result<()> {
    // A caron is an inverted caret. Moving it below the base changes the slot indicator.
    test_braille("Nemeth", "<math><mover><mi>u</mi><mo>&#x2C7;</mo></mover></math>", "⠐⠥⠣⠸⠩⠻")?;
    test_braille("Nemeth", "<math><munder><mi>u</mi><mo>&#x30C;</mo></munder></math>", "⠐⠥⠩⠸⠩⠻")?;
    return Ok(());
}

#[test]
fn decomposed_negated_relations() -> Result<()> {
    // Nemeth 21.1: an oblique negation precedes the complete comparison sign.
    test_braille("Nemeth", "<math><mi>u</mi><mo>∥&#x338;</mo><mi>v</mi></math>", "⠥⠀⠌⠫⠇⠀⠧")?;
    test_braille("Nemeth", "<math><mi>u</mi><mo>∦</mo><mi>v</mi></math>", "⠥⠀⠌⠫⠇⠀⠧")?;
    test_braille("Nemeth", "<math><mi>u</mi><mo>=&#x338;</mo><mi>v</mi></math>", "⠥⠀⠌⠨⠅⠀⠧")?;
    test_braille("Nemeth", "<math><mi>u</mi><mo>∋&#x338;</mo><mi>v</mi></math>", "⠥⠀⠌⠈⠢⠀⠧")?;
    return test_braille("Nemeth", "<math><mi>u</mi><mo>∥</mo><mi>v</mi></math>", "⠥⠀⠫⠇⠀⠧");
}

#[test]
fn wave003_single_letter_text_modifier() -> Result<()> {
    // The rendered single letter has two dots, including when encoded as mtext.
    test_braille("Nemeth", "<math><mover><mtext>v</mtext><mo>¨</mo></mover></math>", "⠐⠧⠣⠡⠡⠻")?;
    return test_braille("Nemeth", "<math><munder><mtext>v</mtext><mo>&#x308;</mo></munder></math>", "⠐⠧⠩⠡⠡⠻");
}

#[test]
fn wave003_caron_on_an_expression() -> Result<()> {
    // A caret modifier applies to the whole scripted base.
    let xml = "<math><mover><msup><mi>v</mi><mn>4</mn></msup><mo>ˇ</mo></mover></math>";
    return test_braille("Nemeth", xml, "⠐⠧⠘⠲⠐⠣⠸⠩⠻");
}

#[test]
fn wave003_crossed_h_identifier() -> Result<()> {
    // The crossed-h sign is the same in either Unicode spelling of the mathematical identifier.
    test_braille("Nemeth", "<math><mi>ħ</mi></math>", "⠈⠓")?;
    test_braille("Nemeth", "<math><mi>ℏ</mi></math>", "⠈⠓")?;
    return test_braille("Nemeth", "<math><mi>ħ</mi><mo>+</mo><mi>ℏ</mi></math>", "⠈⠓⠬⠈⠓");
}

#[test]
fn wave004_visible_not_uses_technical_fallback() -> Result<()> {
    // Unprovided visible NOT uses MathCAT’s existing Unicode escape, unlike relation negation or an omission.
    test_braille("Nemeth", r#"<math><mo>¬</mo></math>"#, "⠄⠸⠡⠭⠐⠴⠴⠴⠴⠁⠉⠄")?;
    test_braille("Nemeth", r#"<math><mi>¬</mi></math>"#, "⠄⠸⠡⠭⠐⠴⠴⠴⠴⠁⠉⠄")?;
    test_braille("Nemeth", r#"<math><mo>¬</mo><mi>v</mi></math>"#, "⠄⠸⠡⠭⠐⠴⠴⠴⠴⠁⠉⠄⠰⠧")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>≠</mo><mi>w</mi></math>"#, "⠧⠀⠌⠨⠅⠀⠺")?;
    test_braille("Nemeth", r#"<math><mspace width="0.5em"/></math>"#, "⠿")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⁢</mo><mi>w</mi></math>"#, "⠧⠺")?;
    return Ok(());
}

#[test]
fn wave004_comparison_negation_retains_comparison_spacing() -> Result<()> {
    // Rule 21.1 prefixes the entire comparison. Separate ordinary infix spacing remains (21.13).
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∝̸</mo><mi>w</mi></math>"#, "⠧⠀⠌⠸⠿⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⟂̸</mo><mi>w</mi></math>"#, "⠧⠀⠌⠫⠏⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>≪̸</mo><mi>w</mi></math>"#, "⠧⠀⠌⠐⠅⠈⠐⠅⠻⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋠</mo><mi>w</mi></math>"#, "⠧⠀⠌⠨⠐⠅⠱⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋠</mo><mi>w</mi></math>"#, "⠧⠀⠌⠨⠐⠅⠱⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋡</mo><mi>w</mi></math>"#, "⠧⠀⠌⠨⠨⠐⠱⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋡</mo><mi>w</mi></math>"#, "⠧⠀⠌⠨⠨⠐⠱⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∝</mo><mi>w</mi></math>"#, "⠧⠀⠸⠿⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∉</mo><mi>w</mi></math>"#, "⠧⠀⠌⠈⠑⠀⠺")?;
    return Ok(());
}

#[test]
fn wave004_serif_variants_of_union_and_intersection() -> Result<()> {
    // The standardized serif forms remain the same union and intersection signs (Rule 20).
    test_braille("Nemeth", r#"<math><mi>v</mi><mi>∪︀</mi><mi>w</mi></math>"#, "⠧⠨⠬⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∪︀</mo><mi>w</mi></math>"#, "⠧⠨⠬⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mi>∩︀</mi><mi>w</mi></math>"#, "⠧⠨⠩⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∩︀</mo><mi>w</mi></math>"#, "⠧⠨⠩⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∪</mo><mi>w</mi></math>"#, "⠧⠨⠬⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>∩</mo><mi>w</mi></math>"#, "⠧⠨⠩⠺")?;
    return Ok(());
}

#[test]
fn wave004_retain_multiple_dots_over_a_compound_expression() -> Result<()> {
    // Directly-over/under modifiers retain all their dots and apply to the authored base (15.2, 15.16).
    test_braille("Nemeth", r#"<math><mover><msub><mi>v</mi><mi>q</mi></msub><mo>¨</mo></mover></math>"#, "⠐⠧⠰⠟⠐⠣⠡⠡⠻")?;
    test_braille("Nemeth", r#"<math><munderover><mo>=</mo><mo>¨</mo><mo>¨</mo></munderover></math>"#, "⠐⠨⠅⠩⠡⠡⠣⠡⠡⠻")?;
    test_braille("Nemeth", r#"<math><mo>⩷</mo></math>"#, "⠐⠨⠅⠩⠡⠡⠣⠡⠡⠻")?;
    test_braille("Nemeth", r#"<math><mover><mi>v</mi><mo>˙</mo></mover></math>"#, "⠐⠧⠣⠡⠻")?;
    test_braille("Nemeth", r#"<math><mover><mi>v</mi><mo>̇</mo></mover></math>"#, "⠐⠧⠣⠡⠻")?;
    return Ok(());
}

#[test]
fn wave004_compare_nested_inclusion_signs() -> Result<()> {
    // Nested signs use the two inclusion components with superposition and a terminator (21.12).
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋐</mo><mi>w</mi></math>"#, "⠧⠀⠸⠐⠅⠈⠸⠐⠅⠻⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⋑</mo><mi>w</mi></math>"#, "⠧⠀⠸⠨⠂⠈⠸⠨⠂⠻⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⊂</mo><mi>w</mi></math>"#, "⠧⠀⠸⠐⠅⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>⊃</mo><mi>w</mi></math>"#, "⠧⠀⠸⠨⠂⠀⠺")?;
    test_braille("Nemeth", r#"<math><mi>v</mi><mo>≪</mo><mi>w</mi></math>"#, "⠧⠀⠐⠅⠈⠐⠅⠻⠀⠺")?;
    return Ok(());
}

// Same final cells, different origins: Unicode fallback versus authored braille.
#[test]
fn unicode_fallback_provenance() {
    use libmathcat::{abs_rules_dir_path, get_braille, get_braille_with_diagnostics, set_mathml, set_preference, set_rules_dir, BrailleDiagnostic};

    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_preference("Language", "en").unwrap();
    set_preference("BrailleCode", "Nemeth").unwrap();
    set_preference("BrailleNavHighlight", "Off").unwrap();
    let cells = "⠄⠸⠡⠭⠐⠴⠴⠴⠴⠁⠉⠄";
    set_mathml("<math><mo>¬</mo></math>").unwrap();
    let generated = get_braille_with_diagnostics("").unwrap();
    assert_eq!(generated.cells, cells);
    assert_eq!(get_braille("").unwrap(), cells);
    assert_eq!(generated.diagnostics, [BrailleDiagnostic::UnicodeFallback { character: '¬' }]);

    set_mathml(format!("<math><mtext>{cells}</mtext></math>")).unwrap();
    let authored = get_braille_with_diagnostics("").unwrap();
    assert_eq!(authored.cells, cells);
    assert!(authored.diagnostics.is_empty());
}

// Both replacement contexts report events, in order, without changing the cells.
#[test]
fn unicode_fallback_provenance_contexts() {
    use libmathcat::{abs_rules_dir_path, get_braille, get_braille_with_diagnostics, set_mathml, set_preference, set_rules_dir, BrailleDiagnostic};

    set_rules_dir(abs_rules_dir_path()).unwrap();
    set_preference("Language", "en").unwrap();
    set_preference("BrailleCode", "Nemeth").unwrap();
    set_preference("BrailleNavHighlight", "All").unwrap();
    for (markup, id, characters) in [
        ("<math><mtext id='check'>☯🧪☯</mtext></math>", "check", "☯🧪☯"),
        ("<math><ms lquote='☯'>z</ms></math>", "", "☯"),
        ("<math><mfrac><mn>1</mn><mn>2</mn></mfrac></math>", "", ""),
        ("<math/>", "", ""),
    ] {
        set_mathml(markup).unwrap();
        let translation = get_braille_with_diagnostics(id).unwrap();
        assert_eq!(translation.cells, get_braille(id).unwrap());
        assert_eq!(
            translation.diagnostics,
            characters.chars().map(|character| BrailleDiagnostic::UnicodeFallback { character }).collect::<Vec<_>>(),
            "{markup}"
        );
    }
}
