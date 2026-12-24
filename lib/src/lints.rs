use crate::lints;

lints! {
    bool_comparison,
    empty_let_in,
    manual_inherit,
    manual_inherit_from,
    legacy_let_syntax,
    collapsible_let_in,
    eta_reduction,
    useless_parens,
    // unquoted_splice,
    empty_pattern,
    redundant_pattern_bind,
    unquoted_uri,
    empty_inherit,
    deprecated_to_path,
    bool_simplification,
    useless_has_attr,
    repeated_keys,
    empty_list_concat
}

pub mod options {
    //! Configurable options for individual lints.
    pub use super::repeated_keys::{
        DEFAULT_THRESHOLD as REPEATED_KEYS_DEFAULT_THRESHOLD,
        set_threshold as set_repeated_keys_threshold,
    };
}
