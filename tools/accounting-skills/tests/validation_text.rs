// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

use accounting_skills::validation::check_sensitive_content;

#[test]
fn long_documents_preserve_rule_order_and_waivers() {
    let prose = "Review the figures and record findings. ".repeat(5_000);
    check_sensitive_content(&prose, &[]).unwrap();

    // Each amount is a possible identifier until the decimal rule excludes it.
    let mut amounts = "10000.00 ".repeat(22_223);
    check_sensitive_content(&amounts, &[]).unwrap();
    amounts.push_str("Pty\nLtd and review&#64;example.invalid");
    assert_eq!(
        check_sensitive_content(&amounts, &[])
            .unwrap_err()
            .to_string(),
        "possible email address"
    );
    assert_eq!(
        check_sensitive_content(&amounts, &["email address".into()])
            .unwrap_err()
            .to_string(),
        "possible realistic entity suffix"
    );
}

#[test]
fn waivers_preserve_rule_order_across_unicode_versions() {
    // Python 3.14 sees only the email. Python 3.15 sees only the phone number.
    let text = "&#x10940;review@example.invalid and phone &#x11de1;";
    assert_eq!(
        check_sensitive_content(text, &[]).unwrap_err().to_string(),
        "possible email address"
    );
    assert_eq!(
        check_sensitive_content(text, &["email address".into()])
            .unwrap_err()
            .to_string(),
        "possible phone number"
    );
}
