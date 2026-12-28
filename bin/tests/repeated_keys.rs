mod _utils;

use indoc::indoc;

use macros::generate_tests;

generate_tests! {
    rule: repeated_keys,
    expressions: [
        // fine
        "{ foo.bar = 1; }",

        // do not raise on rec
        indoc! {"
            rec {
              foo.x = foo.y;
              foo.y = 2;
              foo.z = 3;
            }
        "},

        // exactly 3 occurrences
        indoc! {r#"
            {
              foo.bar = 1;
              foo.baz."hello" = 1;
              foo.again = 1;
            }
        "#},

        // more than 3, omit the extra
        indoc! {"
            {
              foo.baz.bar1 = 1;
              foo.baz.bar2 = 2;
              foo.baz.bar3 = 3;
              foo.baz.bar4 = 4;
              foo.baz.bar5 = 5;
            }
        "},
    ],
}

fn lint_with_threshold(expression: &str, threshold: usize) -> String {
    use std::io::Write as _;

    let mut config = tempfile::NamedTempFile::with_suffix(".toml").unwrap();
    writeln!(config, "[repeated_keys]\nthreshold = {threshold}").unwrap();
    let config_path = config.path().to_str().unwrap().to_owned();
    _utils::test_cli(expression, &["check", "--config", &config_path]).unwrap()
}

const TWO_REPEATS: &str = indoc! {"
    {
      foo.a = 1;
      foo.b = 2;
    }
"};

const THREE_REPEATS: &str = indoc! {"
    {
      foo.a = 1;
      foo.b = 2;
      foo.c = 3;
    }
"};

#[test]
fn repeated_keys_threshold_lowered() {
    let stdout = lint_with_threshold(TWO_REPEATS, 2);
    insta::assert_snapshot!("threshold_2_two_repeats", stdout);
}

#[test]
fn repeated_keys_threshold_raised() {
    let stdout = lint_with_threshold(THREE_REPEATS, 4);
    assert_eq!(stdout, "");
}

#[test]
fn repeated_keys_threshold_default_ignores_two() {
    let stdout = _utils::test_cli(TWO_REPEATS, &["check"]).unwrap();
    assert_eq!(stdout, "");
}
