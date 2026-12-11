use crate::app::{Route, Ui};
use dioxus::prelude::*;
use nosleep_core::bug_report::{issue_url, validate, BugField, BugLabel, BugReportDraft};
use nosleep_core::dependencies::Dependencies;
use nosleep_core::i18n::Key;

/// Bug report form. Typed draft, typed errors, localized here. Sending is a normal link
/// to a pre-filled GitHub issue: no token inside the app.
#[component]
pub fn ReportView() -> Element {
    let deps = use_context::<Dependencies>();
    let lang = (use_context::<Ui>().lang)();
    let mut title = use_signal(String::new);
    let mut description = use_signal(String::new);
    let mut label = use_signal(BugLabel::default);
    let mut attempted = use_signal(|| false);

    let draft = BugReportDraft {
        title: title(),
        description: description(),
        label: label(),
    };
    let errors = validate(&draft);
    let href = issue_url(&deps.config.issues_repo, &draft, &deps.config.app_info)
        .map(|u| u.to_string())
        .unwrap_or_else(|_| "#".to_owned());
    let valid = errors.is_empty();
    let show = attempted();

    rsx! {
        div { class: "form",
            nav { class: "article-nav",
                Link { class: "icon-btn back", to: Route::Home {}, "← {lang.t(Key::Back)}" }
            }
            h1 { "{lang.t(Key::ReportBug)}" }
            div { class: "field",
                label { r#for: "bug-title", "{lang.t(Key::BugTitleLabel)}" }
                input { id: "bug-title", value: "{title}", oninput: move |e| title.set(e.value()) }
                if show {
                    for err in errors.iter().filter(|e| e.field() == BugField::Title) {
                        p { class: "error-text", "{lang.form_error_text(*err)}" }
                    }
                }
            }
            div { class: "field",
                label { r#for: "bug-description", "{lang.t(Key::BugDescriptionLabel)}" }
                textarea { id: "bug-description", value: "{description}", oninput: move |e| description.set(e.value()) }
                if show {
                    for err in errors.iter().filter(|e| e.field() == BugField::Description) {
                        p { class: "error-text", "{lang.form_error_text(*err)}" }
                    }
                }
            }
            div { class: "field",
                label { id: "bug-type-label", "{lang.t(Key::BugTypeLabel)}" }
                div { class: "chips", role: "group", "aria-labelledby": "bug-type-label",
                    for l in BugLabel::ALL {
                        button {
                            key: "{l.name()}",
                            class: if l == label() { "chip active" } else { "chip" },
                            onclick: move |_| label.set(l),
                            "{lang.bug_label_name(l)}"
                        }
                    }
                }
            }
            p { class: "hint", "{lang.t(Key::BugHint)}" }
            a {
                class: "btn", href: "{href}", target: "_blank", rel: "noopener noreferrer",
                onclick: move |e| {
                    attempted.set(true);
                    if !valid {
                        e.prevent_default();
                    }
                },
                "{lang.t(Key::BugOpen)} ↗"
            }
        }
    }
}
