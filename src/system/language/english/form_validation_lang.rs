//! Port of `system/language/english/form_validation_lang.php`.

pub fn lines() -> &'static [(&'static str, &'static str)] {
    &[
        ("form_validation_required", "The {field} field is required."),
        (
            "form_validation_isset",
            "The {field} field must have a value.",
        ),
        (
            "form_validation_valid_email",
            "The {field} field must contain a valid email address.",
        ),
        (
            "form_validation_valid_emails",
            "The {field} field must contain all valid email addresses.",
        ),
        (
            "form_validation_valid_url",
            "The {field} field must contain a valid URL.",
        ),
        (
            "form_validation_valid_ip",
            "The {field} field must contain a valid IP.",
        ),
        (
            "form_validation_min_length",
            "The {field} field must be at least {param} characters in length.",
        ),
        (
            "form_validation_max_length",
            "The {field} field cannot exceed {param} characters in length.",
        ),
        (
            "form_validation_exact_length",
            "The {field} field must be exactly {param} characters in length.",
        ),
        (
            "form_validation_alpha",
            "The {field} field may only contain alphabetical characters.",
        ),
        (
            "form_validation_alpha_numeric",
            "The {field} field may only contain alpha-numeric characters.",
        ),
        (
            "form_validation_alpha_numeric_spaces",
            "The {field} field may only contain alpha-numeric characters and spaces.",
        ),
        (
            "form_validation_alpha_dash",
            "The {field} field may only contain alpha-numeric characters, underscores, and dashes.",
        ),
        (
            "form_validation_numeric",
            "The {field} field must contain only numbers.",
        ),
        (
            "form_validation_integer",
            "The {field} field must contain an integer.",
        ),
        (
            "form_validation_matches",
            "The {field} field does not match the {param} field.",
        ),
        (
            "form_validation_is_unique",
            "The {field} field must contain a unique value.",
        ),
    ]
}
