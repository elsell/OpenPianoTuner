// Generated from words/. Change it there, then run `npm run generate` in design/.
#![cfg_attr(rustfmt, rustfmt_skip)]
//! Every text the core words, as a function that takes what the text needs.

use super::{Language, Number, Say};
use std::borrow::Cow::Borrowed;

/// Every language there is, English first. Those for tests are only for a device that asks for them.
pub static LANGUAGES: [Language; 4] = [
    Language { tag: Borrowed("en"), name: Borrowed("English"), test: false, right_to_left: false, texts: Borrowed(include_str!("../../words/en.ftl")) },
    Language { tag: Borrowed("es"), name: Borrowed("Español"), test: false, right_to_left: false, texts: Borrowed(include_str!("../../words/es.ftl")) },
    Language { tag: Borrowed("en-XA"), name: Borrowed("Test: long words"), test: true, right_to_left: false, texts: Borrowed(include_str!("../../words/en-XA.ftl")) },
    Language { tag: Borrowed("ar-XB"), name: Borrowed("Test: right to left"), test: true, right_to_left: true, texts: Borrowed(include_str!("../../words/ar-XB.ftl")) },
];

/// The texts that screens and apps show as they are, with what an app fills in. They get all of them at the start and when the language changes.
pub static SHOWN: [(&str, &[&str]); 599] = [
    ("app-back", &[]),
    ("app-close", &[]),
    ("app-waiting", &[]),
    ("app-done", &[]),
    ("app-choose", &[]),
    ("app-photo-elsewhere", &[]),
    ("app-clear", &[]),
    ("app-open", &[]),
    ("app-folded", &[]),
    ("app-controls", &[]),
    ("app-screens", &[]),
    ("app-more", &[]),
    ("app-larger", &["graph"]),
    ("app-smaller", &["graph"]),
    ("app-whole", &[]),
    ("app-larger-short", &[]),
    ("app-smaller-short", &[]),
    ("app-graphs", &[]),
    ("app-page", &["screen"]),
    ("tab-today", &[]),
    ("tab-sweep", &[]),
    ("tab-tune", &[]),
    ("tab-check", &[]),
    ("tab-octave", &[]),
    ("tab-client", &[]),
    ("tuning-leave", &[]),
    ("today-go-on", &[]),
    ("today-visit", &[]),
    ("today-start", &[]),
    ("today-all-due", &[]),
    ("today-unpaid", &[]),
    ("today-lately", &[]),
    ("today-all-activity", &[]),
    ("shared-test-piano", &[]),
    ("shared-settings", &[]),
    ("shared-tuning-plan", &[]),
    ("shared-key-down", &[]),
    ("shared-key-up", &[]),
    ("shared-ok", &[]),
    ("shared-check", &[]),
    ("shared-done", &[]),
    ("shared-usual-settings", &[]),
    ("shared-advanced", &[]),
    ("shared-grand", &[]),
    ("shared-upright", &[]),
    ("shared-a4", &[]),
    ("shared-hertz", &[]),
    ("sweep-methods", &[]),
    ("sweep-restart", &[]),
    ("sweep-skip", &[]),
    ("sweep-before", &[]),
    ("sweep-after", &[]),
    ("sweep-this-key", &[]),
    ("sweep-tries", &[]),
    ("sweep-partials", &[]),
    ("sweep-stiffness-label", &[]),
    ("sweep-last-key", &[]),
    ("sweep-level", &[]),
    ("sweep-keys", &[]),
    ("sweep-keys-drawing", &[]),
    ("sweep-time", &[]),
    ("sweep-strikes-per-key", &[]),
    ("sweep-redo-weak", &[]),
    ("sweep-stiffness-title", &[]),
    ("sweep-stiffness-drawing", &[]),
    ("sweep-curve", &[]),
    ("sweep-curve-drawing", &[]),
    ("sweep-lock", &[]),
    ("sweep-unlock", &[]),
    ("tune-sweep-first", &[]),
    ("tune-skip-sweep", &[]),
    ("tune-previous-step", &[]),
    ("tune-next-step", &[]),
    ("tune-stop-following", &[]),
    ("tune-dial", &[]),
    ("tune-show-trace", &[]),
    ("tune-show-beats", &[]),
    ("tune-trace-small", &[]),
    ("tune-beats-small", &[]),
    ("tune-unison", &[]),
    ("tune-target", &[]),
    ("tune-ring", &[]),
    ("tune-visit", &[]),
    ("tune-keyboard", &[]),
    ("tune-graph-curve", &[]),
    ("tune-graph-curve-drawing", &[]),
    ("tune-graph-key", &[]),
    ("tune-graph-key-empty", &[]),
    ("tune-graph-time", &[]),
    ("tune-graph-time-drawing", &[]),
    ("tune-graph-spectrum", &[]),
    ("tune-graph-spectrum-drawing", &[]),
    ("tune-graph-spectrogram", &[]),
    ("tune-graph-spectrogram-detail", &[]),
    ("tune-graph-spectrogram-drawing", &[]),
    ("tune-graph-partials", &[]),
    ("tune-graph-partials-drawing", &[]),
    ("tune-graph-stiffness", &[]),
    ("tune-graph-stiffness-drawing", &[]),
    ("tune-graph-sound", &[]),
    ("tune-graph-sound-drawing", &[]),
    ("tune-graph-filtered", &[]),
    ("tune-graph-filtered-drawing", &[]),
    ("tune-graph-rises", &[]),
    ("tune-graph-rises-drawing", &[]),
    ("tune-graph-decisions", &[]),
    ("tune-graph-decisions-empty", &[]),
    ("tune-graph-trace", &[]),
    ("tune-graph-trace-drawing", &[]),
    ("tune-graph-beats", &[]),
    ("tune-graph-beats-drawing", &[]),
    ("check-upper", &[]),
    ("check-upper-drawing", &[]),
    ("check-interval-title", &[]),
    ("check-interval-detail", &[]),
    ("check-expected", &[]),
    ("check-heard", &[]),
    ("check-sure", &[]),
    ("check-beating-drawing", &[]),
    ("check-gauge-drawing", &[]),
    ("check-visit", &[]),
    ("check-visit-detail", &[]),
    ("check-visit-drawing", &[]),
    ("check-saved", &[]),
    ("check-saved-why", &[]),
    ("check-saved-empty", &[]),
    ("octave-question", &[]),
    ("octave-how", &[]),
    ("octave-start-drawing", &[]),
    ("octave-start", &[]),
    ("octave-what", &[]),
    ("octave-on-tune", &[]),
    ("octave-width-label", &[]),
    ("octave-types-drawing", &[]),
    ("octave-pairs", &[]),
    ("octave-beats", &[]),
    ("octave-beats-drawing", &[]),
    ("octave-session", &[]),
    ("octave-session-empty", &[]),
    ("client-self-check", &[]),
    ("client-show", &[]),
    ("client-empty", &[]),
    ("client-empty-why", &[]),
    ("client-before", &[]),
    ("client-after", &[]),
    ("client-both", &[]),
    ("client-visit", &[]),
    ("client-curve", &[]),
    ("client-curve-drawing", &[]),
    ("client-keyboard", &[]),
    ("client-in-tune", &[]),
    ("client-clean-unisons", &[]),
    ("self-check-stop", &[]),
    ("self-check-drawing", &[]),
    ("self-check-skip", &[]),
    ("self-check-results", &[]),
    ("self-check-results-empty", &[]),
    ("self-check-send", &[]),
    ("self-check-send-why", &[]),
    ("pianos-title", &[]),
    ("pianos-new", &[]),
    ("pianos-new-visit", &[]),
    ("pianos-new-visit-why", &[]),
    ("pianos-start-visit", &[]),
    ("pianos-keep-visit", &[]),
    ("pianos-go-on", &[]),
    ("pianos-visit", &[]),
    ("pianos-settings", &[]),
    ("pianos-find", &[]),
    ("pianos-find-example", &[]),
    ("pianos-self-check", &[]),
    ("pianos-open", &[]),
    ("pianos-empty", &[]),
    ("pianos-not-found", &[]),
    ("new-piano-title", &[]),
    ("new-piano-plain", &[]),
    ("new-piano-name", &[]),
    ("new-piano-name-example", &[]),
    ("new-piano-client", &[]),
    ("new-piano-add", &[]),
    ("clients-title", &[]),
    ("clients-new", &[]),
    ("clients-empty", &[]),
    ("clients-empty-why", &[]),
    ("clients-find", &[]),
    ("clients-find-example", &[]),
    ("clients-not-found", &[]),
    ("client-info-edit", &[]),
    ("client-info-no-ways", &[]),
    ("client-info-pianos", &[]),
    ("client-info-no-pianos", &[]),
    ("client-info-add-piano", &[]),
    ("client-info-visits", &[]),
    ("client-info-no-visits", &[]),
    ("client-edit-name", &[]),
    ("client-edit-phone", &[]),
    ("client-edit-email", &[]),
    ("client-edit-address", &[]),
    ("client-edit-note", &[]),
    ("client-edit-note-example", &[]),
    ("client-edit-add", &[]),
    ("client-edit-delete", &[]),
    ("client-edit-delete-why", &[]),
    ("client-edit-delete-yes", &[]),
    ("client-edit-keep", &[]),
    ("card-look", &[]),
    ("card-client", &[]),
    ("card-whose", &[]),
    ("card-open-client", &[]),
    ("card-new-client", &[]),
    ("card-visits", &[]),
    ("card-photos", &[]),
    ("card-next", &[]),
    ("card-next-why", &[]),
    ("card-every", &[]),
    ("card-tuned-before", &[]),
    ("card-no-day", &[]),
    ("card-next-day", &[]),
    ("card-next-by-months", &[]),
    ("card-piano", &[]),
    ("card-maker", &[]),
    ("card-maker-example", &[]),
    ("card-serial", &[]),
    ("card-year", &[]),
    ("card-place", &[]),
    ("card-place-example", &[]),
    ("visit-note", &[]),
    ("visit-note-example", &[]),
    ("visit-tuned", &[]),
    ("visit-tuned-why", &[]),
    ("visit-parts-label", &[]),
    ("visit-parts-why", &[]),
    ("visit-checklist", &[]),
    ("visit-photos", &[]),
    ("visit-photos-none", &[]),
    ("inspection-title", &[]),
    ("inspection-measured", &[]),
    ("inspection-measured-none", &[]),
    ("inspection-parts", &[]),
    ("part-note", &[]),
    ("part-note-example", &[]),
    ("part-photos", &[]),
    ("part-photos-none", &[]),
    ("photo-take", &[]),
    ("photo-choose", &[]),
    ("photo-of", &[]),
    ("photo-note", &[]),
    ("photo-delete", &[]),
    ("photo-delete-why", &[]),
    ("photo-delete-yes", &[]),
    ("photo-keep", &[]),
    ("due-title", &[]),
    ("due-empty", &[]),
    ("due-empty-why", &[]),
    ("due-now", &[]),
    ("due-none-now", &[]),
    ("due-soon", &[]),
    ("due-none-soon", &[]),
    ("due-remind", &[]),
    ("due-remind-why", &[]),
    ("due-remind-refused", &[]),
    ("due-usual", &[]),
    ("due-usual-why", &[]),
    ("reminder-letter", &[]),
    ("reminder-no-ways", &[]),
    ("reminder-later", &[]),
    ("reminder-card", &[]),
    ("activity-title", &[]),
    ("activity-empty", &[]),
    ("piano-settings-title", &[]),
    ("piano-settings-this", &[]),
    ("piano-settings-name", &[]),
    ("piano-settings-kind", &[]),
    ("piano-settings-lowest-plain", &[]),
    ("piano-settings-tuning", &[]),
    ("piano-settings-methods", &[]),
    ("piano-settings-plan", &[]),
    ("piano-settings-last-tuning", &[]),
    ("piano-settings-strikes", &[]),
    ("piano-settings-export", &[]),
    ("piano-settings-move", &[]),
    ("move-strikes-title", &[]),
    ("move-strikes-empty", &[]),
    ("move-strikes-stay", &[]),
    ("move-strikes-to", &[]),
    ("move-strikes-piano", &[]),
    ("move-strikes-move", &[]),
    ("methods-title", &[]),
    ("methods-drawing", &[]),
    ("methods-curve", &[]),
    ("methods-curve-why", &[]),
    ("methods-show-sweep", &[]),
    ("stiffness-title", &[]),
    ("stiffness-keyboard", &[]),
    ("stiffness-string", &[]),
    ("stiffness-fit", &[]),
    ("plan-pitch-raise", &[]),
    ("plan-order", &[]),
    ("plan-temperament", &[]),
    ("steps-empty", &[]),
    ("pitch-raise-title", &[]),
    ("pitch-raise-drawing", &[]),
    ("pitch-raise-why", &[]),
    ("pitch-raise-why-text", &[]),
    ("pitch-raise-guess", &[]),
    ("pitch-raise-guess-why", &[]),
    ("pitch-raise-limits", &[]),
    ("pitch-raise-limits-why", &[]),
    ("pitch-raise-most", &[]),
    ("pitch-raise-most-usual", &[]),
    ("pitch-raise-most-careful", &[]),
    ("pitch-raise-kind", &[]),
    ("temperament-title", &[]),
    ("temperament-drawing", &[]),
    ("temperament-what", &[]),
    ("temperament-what-text", &[]),
    ("temperament-years", &[]),
    ("last-tuning-title", &[]),
    ("last-tuning-empty", &[]),
    ("last-tuning-empty-why", &[]),
    ("last-tuning-drawing", &[]),
    ("last-tuning-likely", &[]),
    ("settings-pianos", &[]),
    ("settings-this-piano", &[]),
    ("settings-new-pianos", &[]),
    ("settings-new-pianos-why", &[]),
    ("settings-curve", &[]),
    ("settings-temperament", &[]),
    ("settings-look", &[]),
    ("settings-theme", &[]),
    ("settings-theme-device", &[]),
    ("settings-theme-light", &[]),
    ("settings-theme-dark", &[]),
    ("settings-language", &[]),
    ("settings-key-names", &[]),
    ("settings-news", &[]),
    ("account-title", &[]),
    ("account-server", &[]),
    ("account-server-example", &[]),
    ("account-sign-in", &[]),
    ("account-sync", &[]),
    ("account-here", &[]),
    ("account-what-goes", &[]),
    ("account-files", &[]),
    ("account-mobile-data", &[]),
    ("account-sign-out", &[]),
    ("account-sign-out-why", &[]),
    ("advanced-detector", &[]),
    ("advanced-detector-why", &[]),
    ("advanced-test-piano-why", &[]),
    ("advanced-record", &[]),
    ("advanced-record-why", &[]),
    ("advanced-version", &[]),
    ("news-title", &[]),
    ("news-empty", &[]),
    ("recording-title", &[]),
    ("recording-tuned", &[]),
    ("recording-tuned-unknown", &[]),
    ("recording-tuned-before", &[]),
    ("recording-tuned-after", &[]),
    ("recording-new", &[]),
    ("recording-export", &[]),
    ("recording-parts", &[]),
    ("recording-level", &[]),
    ("recording-ready", &[]),
    ("recording-skip", &[]),
    ("recording-pause", &[]),
    ("test-piano-why", &[]),
    ("test-piano-key", &[]),
    ("test-piano-strike", &[]),
    ("test-piano-closer", &[]),
    ("test-piano-next", &[]),
    ("test-piano-tuned", &[]),
    ("test-piano-strings", &[]),
    ("test-piano-one", &[]),
    ("test-piano-two", &[]),
    ("test-piano-three", &[]),
    ("test-piano-off", &[]),
    ("test-piano-spread", &[]),
    ("test-piano-together", &[]),
    ("test-piano-upper-off", &[]),
    ("test-piano-strike-check", &[]),
    ("test-piano-octave-from", &[]),
    ("test-piano-octave-width", &[]),
    ("test-piano-strike-octave", &[]),
    ("test-piano-sounds", &[]),
    ("test-piano-sounds-why", &[]),
    ("test-piano-hum", &[]),
    ("test-piano-whistle", &[]),
    ("test-piano-knock", &[]),
    ("test-piano-voice", &[]),
    ("test-piano-quiet", &[]),
    ("client-info-invoices", &[]),
    ("client-info-no-invoices", &[]),
    ("client-info-new-invoice", &[]),
    ("visit-invoice", &[]),
    ("visit-make-invoice", &[]),
    ("earnings-title", &[]),
    ("earnings-empty", &[]),
    ("earnings-empty-why", &[]),
    ("earnings-month", &[]),
    ("earnings-owed-now", &[]),
    ("earnings-chart", &[]),
    ("earnings-chart-why", &[]),
    ("earnings-invoices", &[]),
    ("earnings-open", &[]),
    ("earnings-drafts", &[]),
    ("earnings-paid", &[]),
    ("earnings-all", &[]),
    ("earnings-search", &[]),
    ("earnings-export", &[]),
    ("earnings-export-why", &[]),
    ("earnings-remind", &[]),
    ("earnings-remind-why", &[]),
    ("earnings-remind-refused", &[]),
    ("estimates-title", &[]),
    ("estimate-new", &[]),
    ("estimates-empty", &[]),
    ("estimates-empty-why", &[]),
    ("estimates-none-open", &[]),
    ("estimates-over", &[]),
    ("estimate-send", &[]),
    ("estimate-send-again", &[]),
    ("estimate-total", &[]),
    ("estimate-until-title", &[]),
    ("estimate-yes", &[]),
    ("estimate-no", &[]),
    ("estimate-reopen", &[]),
    ("estimate-make-invoice", &[]),
    ("estimate-note", &[]),
    ("estimate-note-example", &[]),
    ("estimate-copy", &[]),
    ("estimate-delete", &[]),
    ("estimate-delete-yes", &[]),
    ("visit-make-estimate", &[]),
    ("repeats-title", &[]),
    ("repeat-new", &[]),
    ("repeats-empty", &[]),
    ("repeats-empty-why", &[]),
    ("repeats-ready", &[]),
    ("repeats-ready-why", &[]),
    ("repeats-all", &[]),
    ("repeat-title", &[]),
    ("repeat-total", &[]),
    ("repeat-why", &[]),
    ("repeat-make", &[]),
    ("repeat-make-early", &[]),
    ("repeat-skip", &[]),
    ("repeat-go-on", &[]),
    ("repeat-stop", &[]),
    ("repeat-when", &[]),
    ("repeat-how-often", &[]),
    ("repeat-next-title", &[]),
    ("repeat-until", &[]),
    ("repeat-no-end", &[]),
    ("repeat-made", &[]),
    ("repeat-delete", &[]),
    ("repeat-delete-why", &[]),
    ("repeat-delete-yes", &[]),
    ("payplan-heading", &[]),
    ("payplan-at-once", &[]),
    ("payplan-why", &[]),
    ("payplan-parts", &[]),
    ("payplan-parts-why", &[]),
    ("payplan-estimate-why", &[]),
    ("payplan-over", &[]),
    ("payplan-add", &[]),
    ("payplan-how-much", &[]),
    ("payplan-share", &[]),
    ("payplan-rest-why", &[]),
    ("payplan-remove", &[]),
    ("report-title", &[]),
    ("report-period-title", &[]),
    ("report-taken", &[]),
    ("report-ways", &[]),
    ("report-items", &[]),
    ("report-nothing", &[]),
    ("invoice-nameless", &[]),
    ("invoice-nameless-button", &[]),
    ("invoice-changed", &[]),
    ("invoice-work", &[]),
    ("invoice-no-lines", &[]),
    ("invoice-payments", &[]),
    ("invoice-paid-why", &[]),
    ("invoice-details", &[]),
    ("invoice-page-title", &[]),
    ("invoice-client", &[]),
    ("invoice-number-title", &[]),
    ("invoice-on", &[]),
    ("invoice-due-title", &[]),
    ("invoice-no-day", &[]),
    ("invoice-note-title", &[]),
    ("invoice-note-example", &[]),
    ("invoice-copy", &[]),
    ("invoice-cancel", &[]),
    ("invoice-cancel-why", &[]),
    ("invoice-cancel-yes", &[]),
    ("invoice-restore", &[]),
    ("invoice-delete", &[]),
    ("invoice-delete-why", &[]),
    ("invoice-delete-yes", &[]),
    ("invoice-keep", &[]),
    ("items-search", &[]),
    ("items-own", &[]),
    ("items-off", &[]),
    ("line-comes-to", &[]),
    ("line-text", &[]),
    ("line-text-example", &[]),
    ("line-each", &[]),
    ("line-count", &[]),
    ("line-amount", &[]),
    ("line-off-kind", &[]),
    ("line-off", &[]),
    ("line-taxed", &[]),
    ("line-keep", &[]),
    ("line-remove", &[]),
    ("nudge-title", &[]),
    ("nudge-share", &[]),
    ("pay-title", &[]),
    ("pay-what", &[]),
    ("pay-open-invoices", &[]),
    ("pay-total", &[]),
    ("pay-now", &[]),
    ("pay-tip", &[]),
    ("pay-way", &[]),
    ("pay-note", &[]),
    ("pay-given", &[]),
    ("pay-code", &[]),
    ("pay-code-how", &[]),
    ("pay-venmo-why", &[]),
    ("pay-send-link", &[]),
    ("pay-undo", &[]),
    ("pay-receipt", &[]),
    ("pay-close", &[]),
    ("payment-fee", &[]),
    ("payment-fee-why", &[]),
    ("payment-remove", &[]),
    ("payment-remove-why", &[]),
    ("refund-title", &[]),
    ("refund-way", &[]),
    ("refund-why", &[]),
    ("refund-note", &[]),
    ("refund-note-example", &[]),
    ("prices-title", &[]),
    ("prices-why", &[]),
    ("paying-title", &[]),
    ("shop-title", &[]),
    ("shop-no-prices", &[]),
    ("shop-add-price", &[]),
    ("shop-currency", &[]),
    ("shop-you", &[]),
    ("shop-you-why", &[]),
    ("shop-name", &[]),
    ("shop-address", &[]),
    ("shop-phone", &[]),
    ("shop-email", &[]),
    ("shop-venmo-title", &[]),
    ("shop-venmo", &[]),
    ("shop-venmo-example", &[]),
    ("shop-venmo-why", &[]),
    ("shop-venmo-wrong", &[]),
    ("shop-venmo-business", &[]),
    ("shop-venmo-business-why", &[]),
    ("shop-venmo-try", &[]),
    ("shop-tips-title", &[]),
    ("shop-tips", &[]),
    ("shop-tips-why", &[]),
    ("shop-paying", &[]),
    ("shop-terms", &[]),
    ("shop-how-to-pay", &[]),
    ("shop-how-to-pay-example", &[]),
    ("shop-how-to-pay-why", &[]),
    ("shop-tax", &[]),
    ("shop-tax-why", &[]),
    ("shop-tax-rate", &[]),
    ("shop-percent", &[]),
    ("shop-tax-name", &[]),
    ("shop-tax-name-example", &[]),
    ("shop-tax-number", &[]),
    ("price-title", &[]),
    ("price-usual", &[]),
    ("price-usual-why", &[]),
    ("price-remove", &[]),
    ("address-lists-title", &[]),
    ("address-lists-why", &[]),
    ("address-lists-sources", &[]),
    ("past-title", &[]),
    ("past-why", &[]),
    ("past-text", &[]),
    ("past-text-example", &[]),
    ("past-file", &[]),
    ("past-found", &[]),
    ("past-found-why", &[]),
    ("past-change", &[]),
    ("past-trouble", &[]),
    ("past-before", &[]),
    ("past-before-why", &[]),
    ("past-undo", &[]),
    ("past-keep", &[]),
];

fn one_of(word: &'static str, words: &[&str]) -> &'static str {
    debug_assert!(words.contains(&word), "{word} isn't one of {words:?}");
    word
}

/// Named as in words/en/, with what each says in English.
pub mod say {
    #![allow(clippy::too_many_arguments)]
    use super::*;

    // Signed in
    pub fn account_signed_in() -> Say {
        Say::Message("account-signed-in", vec![])
    }

    // Not signed in
    pub fn account_not_signed_in() -> Say {
        Say::Message("account-not-signed-in", vec![])
    }

    // Sign in again
    pub fn account_again() -> Say {
        Say::Message("account-again", vec![])
    }

    // The sign-in ran out. Your pianos are safe on this device. Sign in again to keep them in step.
    pub fn account_again_why() -> Say {
        Say::Message("account-again-why", vec![])
    }

    // The sign-in didn't work. Try it once more.
    pub fn account_failed() -> Say {
        Say::Message("account-failed", vec![])
    }

    // Everything works without an account. Sign in to keep your pianos in step on your other devices.
    pub fn account_can() -> Say {
        Say::Message("account-can", vec![])
    }

    // Everything works without an account. To keep your pianos in step on your other devices, type the address of an Open Piano Tuner server and sign in there.
    pub fn account_needs_server() -> Say {
        Say::Message("account-needs-server", vec![])
    }

    // { $count ->
    //         [one] { $count } change waiting for a connection.
    //        *[other] { $count } changes waiting for a connection.
    //     }
    pub fn sync_waiting_connection(count: usize) -> Say {
        Say::Message("sync-waiting-connection", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } change waiting to be sent.
    //        *[other] { $count } changes waiting to be sent.
    //     }
    pub fn sync_waiting(count: usize) -> Say {
        Say::Message("sync-waiting", vec![("count", Say::Count(count))])
    }

    // Fetching what your other devices have.
    pub fn sync_fetching() -> Say {
        Say::Message("sync-fetching", vec![])
    }

    // No connection to the server.
    pub fn sync_offline() -> Say {
        Say::Message("sync-offline", vec![])
    }

    // { $when ->
    //         [now] No connection to the server. Last in step just now.
    //         [minutes]
    //             { $count ->
    //                 [one] No connection to the server. Last in step { $count } minute ago.
    //                *[other] No connection to the server. Last in step { $count } minutes ago.
    //             }
    //         [hours]
    //             { $count ->
    //                 [one] No connection to the server. Last in step { $count } hour ago.
    //                *[other] No connection to the server. Last in step { $count } hours ago.
    //             }
    //        *[day] No connection to the server. Last in step on { $day }.
    //     }
    pub fn sync_offline_since(when: &'static str, count: usize, day: f64) -> Say {
        Say::Message("sync-offline-since", vec![("when", Say::Word(one_of(when, &["now", "minutes", "hours", "day"]))), ("count", Say::Count(count)), ("day", Say::Day(day))])
    }

    // Changes from another device show up when you stop listening.
    pub fn sync_arrived() -> Say {
        Say::Message("sync-arrived", vec![])
    }

    // Connecting.
    pub fn sync_connecting() -> Say {
        Say::Message("sync-connecting", vec![])
    }

    // { $when ->
    //         [now] In step, just now.
    //         [minutes]
    //             { $count ->
    //                 [one] In step, { $count } minute ago.
    //                *[other] In step, { $count } minutes ago.
    //             }
    //         [hours]
    //             { $count ->
    //                 [one] In step, { $count } hour ago.
    //                *[other] In step, { $count } hours ago.
    //             }
    //        *[day] In step, on { $day }.
    //     }
    pub fn sync_in_step(when: &'static str, count: usize, day: f64) -> Say {
        Say::Message("sync-in-step", vec![("when", Say::Word(one_of(when, &["now", "minutes", "hours", "day"]))), ("count", Say::Count(count)), ("day", Say::Day(day))])
    }

    // { $when ->
    //         [now] In step, just now, but for changes from a newer version of the app. Update this one to see them.
    //         [minutes]
    //             { $count ->
    //                 [one] In step, { $count } minute ago, but for changes from a newer version of the app. Update this one to see them.
    //                *[other] In step, { $count } minutes ago, but for changes from a newer version of the app. Update this one to see them.
    //             }
    //         [hours]
    //             { $count ->
    //                 [one] In step, { $count } hour ago, but for changes from a newer version of the app. Update this one to see them.
    //                *[other] In step, { $count } hours ago, but for changes from a newer version of the app. Update this one to see them.
    //             }
    //        *[day] In step, on { $day }, but for changes from a newer version of the app. Update this one to see them.
    //     }
    pub fn sync_in_step_behind(when: &'static str, count: usize, day: f64) -> Say {
        Say::Message("sync-in-step-behind", vec![("when", Say::Word(one_of(when, &["now", "minutes", "hours", "day"]))), ("count", Say::Count(count)), ("day", Say::Day(day))])
    }

    // { $count ->
    //         [one] The server doesn't take { $count } change. They are safe on this device.
    //        *[other] The server doesn't take { $count } changes. They are safe on this device.
    //     }
    pub fn sync_refused(count: usize) -> Say {
        Say::Message("sync-refused", vec![("count", Say::Count(count))])
    }

    // All of them are on the server.
    pub fn files_all() -> Say {
        Say::Message("files-all", vec![])
    }

    // { $count ->
    //         [one] Sending { $count } to the server.
    //        *[other] Sending { $count } to the server.
    //     }
    pub fn files_sending(count: usize) -> Say {
        Say::Message("files-sending", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } waiting to be sent.
    //        *[other] { $count } waiting to be sent.
    //     }
    pub fn files_wait(count: usize) -> Say {
        Say::Message("files-wait", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } waiting for Wi-Fi.
    //        *[other] { $count } waiting for Wi-Fi.
    //     }
    pub fn files_wait_for_wifi(count: usize) -> Say {
        Say::Message("files-wait-for-wifi", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] Your server has no room left for { $count } of them. It is safe on this device.
    //        *[other] Your server has no room left for { $count } of them. They are safe on this device.
    //     }
    pub fn files_full(count: usize) -> Say {
        Say::Message("files-full", vec![("count", Say::Count(count))])
    }

    // This server doesn't keep sounds and photos yet. They are safe on this device.
    pub fn files_not_kept() -> Say {
        Say::Message("files-not-kept", vec![])
    }

    // { $count ->
    //         [one] The server doesn't take { $count } of them. It is safe on this device.
    //        *[other] The server doesn't take { $count } of them. They are safe on this device.
    //     }
    pub fn files_refused(count: usize) -> Say {
        Say::Message("files-refused", vec![("count", Say::Count(count))])
    }

    // This sound is on the device that heard it.
    pub fn sound_elsewhere() -> Say {
        Say::Message("sound-elsewhere", vec![])
    }

    // This sound isn't on the server yet. It is on the device that heard it.
    pub fn sound_not_sent_yet() -> Say {
        Say::Message("sound-not-sent-yet", vec![])
    }

    // There is no connection to fetch this sound.
    pub fn sound_no_connection() -> Say {
        Say::Message("sound-no-connection", vec![])
    }

    // Suggest addresses as I type
    pub fn addresses_offer() -> Say {
        Say::Message("addresses-offer", vec![])
    }

    // Pick your state once. It works offline too.
    pub fn addresses_offer_why() -> Say {
        Say::Message("addresses-offer-why", vec![])
    }

    // Getting the addresses of { $state }
    pub fn addresses_coming(state: &str) -> Say {
        Say::Message("addresses-coming", vec![("state", Say::Text(state.to_owned()))])
    }

    // You can type on by hand meanwhile.
    pub fn addresses_type_on() -> Say {
        Say::Message("addresses-type-on", vec![])
    }

    // No suggestion for this address
    pub fn addresses_none() -> Say {
        Say::Message("addresses-none", vec![])
    }

    // Type on by hand, or add another state.
    pub fn addresses_none_why() -> Say {
        Say::Message("addresses-none-why", vec![])
    }

    // Getting it
    pub fn addresses_fetching() -> Say {
        Say::Message("addresses-fetching", vec![])
    }

    // It didn't come. Check your connection and tap again.
    pub fn addresses_failed() -> Say {
        Say::Message("addresses-failed", vec![])
    }

    // Many addresses are missing
    pub fn addresses_some() -> Say {
        Say::Message("addresses-some", vec![])
    }

    // Tuned { $date }
    pub fn tuned_on(date: f64) -> Say {
        Say::Message("tuned-on", vec![("date", Say::Date(date))])
    }

    // Not tuned yet
    pub fn never_tuned() -> Say {
        Say::Message("never-tuned", vec![])
    }

    // Tuned { $date }. Due again on { $due }.
    pub fn tuned_and_due(date: f64, due: f64) -> Say {
        Say::Message("tuned-and-due", vec![("date", Say::Date(date)), ("due", Say::Date(due))])
    }

    // Tuned { $date }. Due since { $due }.
    pub fn tuned_and_overdue(date: f64, due: f64) -> Say {
        Say::Message("tuned-and-overdue", vec![("date", Say::Date(date)), ("due", Say::Date(due))])
    }

    // Tuned { $date }. You turned reminders off for this piano.
    pub fn tuned_no_next(date: f64) -> Say {
        Say::Message("tuned-no-next", vec![("date", Say::Date(date))])
    }

    // The next tuning is on { $due }.
    pub fn first_due(due: f64) -> Say {
        Say::Message("first-due", vec![("due", Say::Date(due))])
    }

    // { $n ->
    //         [one] Every month
    //        *[other] Every { $n } months
    //     }
    pub fn every_months(n: usize) -> Say {
        Say::Message("every-months", vec![("n", Say::Count(n))])
    }

    // { $n ->
    //         [one] As usual, every month
    //        *[other] As usual, every { $n } months
    //     }
    pub fn every_usual(n: usize) -> Say {
        Say::Message("every-usual", vec![("n", Say::Count(n))])
    }

    // Don't remind me
    pub fn every_never() -> Say {
        Say::Message("every-never", vec![])
    }

    // { $n ->
    //         [one] { $n } month
    //        *[other] { $n } months
    //     }
    pub fn months(n: usize) -> Say {
        Say::Message("months", vec![("n", Say::Count(n))])
    }

    // No client
    pub fn client_none() -> Say {
        Say::Message("client-none", vec![])
    }

    // { $pianos }. { $tuned }.
    pub fn client_line(pianos: Say, tuned: Say) -> Say {
        Say::Message("client-line", vec![("pianos", pianos), ("tuned", tuned)])
    }

    // { $piano }. { $tuned }.
    pub fn client_line_one(piano: &str, tuned: Say) -> Say {
        Say::Message("client-line-one", vec![("piano", Say::Text(piano.to_owned())), ("tuned", tuned)])
    }

    // No pianos yet
    pub fn client_line_none() -> Say {
        Say::Message("client-line-none", vec![])
    }

    // Due
    pub fn client_due() -> Say {
        Say::Message("client-due", vec![])
    }

    // Call
    pub fn client_call() -> Say {
        Say::Message("client-call", vec![])
    }

    // Text
    pub fn client_text() -> Say {
        Say::Message("client-text", vec![])
    }

    // Email
    pub fn client_email() -> Say {
        Say::Message("client-email", vec![])
    }

    // Directions
    pub fn client_map() -> Say {
        Say::Message("client-map", vec![])
    }

    // New client
    pub fn client_form_new() -> Say {
        Say::Message("client-form-new", vec![])
    }

    // Client details
    pub fn client_form_edit() -> Say {
        Say::Message("client-form-edit", vec![])
    }

    // { $client }. { $tuned }.
    pub fn piano_line(client: &str, tuned: Say) -> Say {
        Say::Message("piano-line", vec![("client", Say::Text(client.to_owned())), ("tuned", tuned)])
    }

    // { $piano }. { $what }
    pub fn piano_and_more(piano: &str, what: Say) -> Say {
        Say::Message("piano-and-more", vec![("piano", Say::Text(piano.to_owned())), ("what", what)])
    }

    // Tuned
    pub fn visit_tuned_badge() -> Say {
        Say::Message("visit-tuned-badge", vec![])
    }

    // No notes yet
    pub fn service_none() -> Say {
        Say::Message("service-none", vec![])
    }

    // Start tuning
    pub fn tuning_start() -> Say {
        Say::Message("tuning-start", vec![])
    }

    // Go on tuning
    pub fn tuning_go_on() -> Say {
        Say::Message("tuning-go-on", vec![])
    }

    // See this tuning
    pub fn tuning_look() -> Say {
        Say::Message("tuning-look", vec![])
    }

    // This visit
    pub fn visit_open() -> Say {
        Say::Message("visit-open", vec![])
    }

    // Start a visit without tuning
    pub fn visit_start() -> Say {
        Say::Message("visit-start", vec![])
    }

    // { $piano }, { $client }
    pub fn piano_and_client(piano: &str, client: &str) -> Say {
        Say::Message("piano-and-client", vec![("piano", Say::Text(piano.to_owned())), ("client", Say::Text(client.to_owned()))])
    }

    // { $keys } struck, from { $from } to { $to }.
    pub fn service_struck(keys: Say, from: f64, to: f64) -> Say {
        Say::Message("service-struck", vec![("keys", keys), ("from", Say::Time(from)), ("to", Say::Time(to))])
    }

    // { $keys } struck, from { $from } to { $to }.
    pub fn service_struck_days(keys: Say, from: f64, to: f64) -> Say {
        Say::Message("service-struck-days", vec![("keys", keys), ("from", Say::Date(from)), ("to", Say::Date(to))])
    }

    // No keys struck at this visit.
    pub fn service_not_struck() -> Say {
        Say::Message("service-not-struck", vec![])
    }

    // { $part ->
    //         [case] Case and finish
    //         [keys] Keys
    //         [action] Action
    //         [hammers] Hammers
    //         [dampers] Dampers
    //         [strings] Strings
    //         [pins] Tuning pins
    //         [bridges] Bridges
    //         [soundboard] Soundboard
    //         [plate] Plate
    //         [pedals] Pedals
    //         [legs] Legs and casters
    //         [room] Room and humidity
    //        *[whole] The whole piano
    //     }
    pub fn part_name(part: &'static str) -> Say {
        Say::Message("part-name", vec![("part", Say::Word(one_of(part, &["case", "keys", "action", "hammers", "dampers", "strings", "pins", "bridges", "soundboard", "plate", "pedals", "legs", "room", "whole"])))])
    }

    // { $part ->
    //         [case] Case
    //         [keys] Keys
    //         [action] Action
    //         [hammers] Hammers
    //         [dampers] Dampers
    //         [strings] Strings
    //         [pins] Pins
    //         [bridges] Bridges
    //         [soundboard] Soundboard
    //         [plate] Plate
    //         [pedals] Pedals
    //         [legs] Legs
    //         [room] Room
    //        *[whole] Piano
    //     }
    pub fn part_short(part: &'static str) -> Say {
        Say::Message("part-short", vec![("part", Say::Word(one_of(part, &["case", "keys", "action", "hammers", "dampers", "strings", "pins", "bridges", "soundboard", "plate", "pedals", "legs", "room", "whole"])))])
    }

    // { $part } ({ $n })
    pub fn part_name_photos(part: &str, n: usize) -> Say {
        Say::Message("part-name-photos", vec![("part", Say::Text(part.to_owned())), ("n", Say::Count(n))])
    }

    // { $how ->
    //         [fine] Fine
    //         [needs] Needs work
    //        *[done] Done
    //     }
    pub fn part_how(how: &'static str) -> Say {
        Say::Message("part-how", vec![("how", Say::Word(one_of(how, &["fine", "needs", "done"])))])
    }

    // Take a look
    pub fn part_look() -> Say {
        Say::Message("part-look", vec![])
    }

    // Needed work on { $date }.
    pub fn part_last_needs(date: f64) -> Say {
        Say::Message("part-last-needs", vec![("date", Say::Date(date))])
    }

    // Needed work on { $date }: { $note }
    pub fn part_last_needs_note(date: f64, note: &str) -> Say {
        Say::Message("part-last-needs-note", vec![("date", Say::Date(date)), ("note", Say::Text(note.to_owned()))])
    }

    // { $n ->
    //         [one] { $n } photo
    //        *[other] { $n } photos
    //     }
    pub fn photos(n: usize) -> Say {
        Say::Message("photos", vec![("n", Say::Count(n))])
    }

    // Open Piano Tuner isn't allowed to use the camera. You can change that in your device's settings.
    pub fn photo_no_camera() -> Say {
        Say::Message("photo-no-camera", vec![])
    }

    // That file can't be opened as a photo here. One saved as JPEG or PNG works everywhere.
    pub fn photo_unreadable() -> Say {
        Say::Message("photo-unreadable", vec![])
    }

    // Not started
    pub fn inspection_none() -> Say {
        Say::Message("inspection-none", vec![])
    }

    // { $n ->
    //         [one] { $n } part needs work
    //        *[other] { $n } parts need work
    //     }
    pub fn inspection_needs(n: usize) -> Say {
        Say::Message("inspection-needs", vec![("n", Say::Count(n))])
    }

    // { $n ->
    //         [one] { $n } part to go
    //        *[other] { $n } parts to go
    //     }
    pub fn inspection_open(n: usize) -> Say {
        Say::Message("inspection-open", vec![("n", Say::Count(n))])
    }

    // Everything is in order
    pub fn inspection_fine() -> Say {
        Say::Message("inspection-fine", vec![])
    }

    // Everything is fine
    pub fn inspection_all_fine() -> Say {
        Say::Message("inspection-all-fine", vec![])
    }

    // The rest is fine
    pub fn inspection_rest_fine() -> Say {
        Say::Message("inspection-rest-fine", vec![])
    }

    // Pitch
    pub fn measured_pitch() -> Say {
        Say::Message("measured-pitch", vec![])
    }

    // { $way ->
    //         [flat] { $cents } cents flat before tuning
    //         [sharp] { $cents } cents sharp before tuning
    //        *[level] On pitch before tuning
    //     }
    pub fn measured_pitch_is(cents: Number, way: &'static str) -> Say {
        Say::Message("measured-pitch-is", vec![("cents", Say::Number(cents)), ("way", Say::Word(one_of(way, &["level", "flat", "sharp"])))])
    }

    // In tune now
    pub fn measured_in_tune() -> Say {
        Say::Message("measured-in-tune", vec![])
    }

    // { $keys } of { $all } keys are within { $cents } cents
    pub fn measured_in_tune_are(keys: usize, all: usize, cents: Number) -> Say {
        Say::Message("measured-in-tune-are", vec![("keys", Say::Count(keys)), ("all", Say::Count(all)), ("cents", Say::Number(cents))])
    }

    // Unisons
    pub fn measured_unisons() -> Say {
        Say::Message("measured-unisons", vec![])
    }

    // No beating heard
    pub fn measured_unisons_clean() -> Say {
        Say::Message("measured-unisons-clean", vec![])
    }

    // Beating at { $keys }
    pub fn measured_unisons_beat(keys: Vec<Say>) -> Say {
        Say::Message("measured-unisons-beat", vec![("keys", Say::List(keys))])
    }

    // Pins hold
    pub fn measured_held() -> Say {
        Say::Message("measured-held", vec![])
    }

    // Every key stayed where you left it
    pub fn measured_held_all() -> Say {
        Say::Message("measured-held-all", vec![])
    }

    // Moved more than { $cents } cents after you left them: { $keys }
    pub fn measured_held_not(cents: Number, keys: Vec<Say>) -> Say {
        Say::Message("measured-held-not", vec![("cents", Say::Number(cents)), ("keys", Say::List(keys))])
    }

    // Took long
    pub fn measured_slow() -> Say {
        Say::Message("measured-slow", vec![])
    }

    // { $keys }
    pub fn measured_slow_are(keys: Vec<Say>) -> Say {
        Say::Message("measured-slow-are", vec![("keys", Say::List(keys))])
    }

    // { $sign }{ $amount }
    pub fn money(sign: &str, amount: Say, currency: &'static str) -> Say {
        Say::Message("money", vec![("sign", Say::Text(sign.to_owned())), ("amount", amount), ("currency", Say::Word(one_of(currency, &["USD", "EUR", "GBP", "CAD", "AUD", "NZD", "CHF", "SEK", "NOK", "DKK", "ISK", "PLN", "CZK", "HUF", "RON", "JPY", "KRW", "CNY", "TWD", "HKD", "SGD", "INR", "BRL", "MXN", "ZAR", "ILS", "TRY"])))])
    }

    // −{ $money }
    pub fn money_below(money: Say) -> Say {
        Say::Message("money-below", vec![("money", money)])
    }

    // Piano tuning
    pub fn invoice_tuning() -> Say {
        Say::Message("invoice-tuning", vec![])
    }

    // Invoice { $number }
    pub fn invoice_number(number: &str) -> Say {
        Say::Message("invoice-number", vec![("number", Say::Text(number.to_owned()))])
    }

    // Not sent
    pub fn invoice_not_sent() -> Say {
        Say::Message("invoice-not-sent", vec![])
    }

    // Not paid yet
    pub fn invoice_open() -> Say {
        Say::Message("invoice-open", vec![])
    }

    // Due { $date }
    pub fn invoice_due(date: f64) -> Say {
        Say::Message("invoice-due", vec![("date", Say::Date(date))])
    }

    // Late since { $date }
    pub fn invoice_late(date: f64) -> Say {
        Say::Message("invoice-late", vec![("date", Say::Date(date))])
    }

    // { $money } paid. The rest is due { $date }.
    pub fn invoice_part_paid(money: Say, date: f64) -> Say {
        Say::Message("invoice-part-paid", vec![("money", money), ("date", Say::Date(date))])
    }

    // { $money } paid
    pub fn invoice_part_paid_no_date(money: Say) -> Say {
        Say::Message("invoice-part-paid-no-date", vec![("money", money)])
    }

    // { $money } paid. The rest is late since { $date }.
    pub fn invoice_part_paid_late(money: Say, date: f64) -> Say {
        Say::Message("invoice-part-paid-late", vec![("money", money), ("date", Say::Date(date))])
    }

    // Paid
    pub fn invoice_paid() -> Say {
        Say::Message("invoice-paid", vec![])
    }

    // Paid { $date }
    pub fn invoice_paid_on(date: f64) -> Say {
        Say::Message("invoice-paid-on", vec![("date", Say::Date(date))])
    }

    // Paid, and { $money } given back
    pub fn invoice_some_back(money: Say) -> Say {
        Say::Message("invoice-some-back", vec![("money", money)])
    }

    // Paid, and all of it given back
    pub fn invoice_all_back() -> Say {
        Say::Message("invoice-all-back", vec![])
    }

    // Cancelled { $date }
    pub fn invoice_cancelled(date: f64) -> Say {
        Say::Message("invoice-cancelled", vec![("date", Say::Date(date))])
    }

    // Something without a name
    pub fn invoice_line_empty() -> Say {
        Say::Message("invoice-line-empty", vec![])
    }

    // On the invoice
    pub fn invoice_line() -> Say {
        Say::Message("invoice-line", vec![])
    }

    // On the estimate
    pub fn estimate_line() -> Say {
        Say::Message("estimate-line", vec![])
    }

    // Something else
    pub fn invoice_add_own() -> Say {
        Say::Message("invoice-add-own", vec![])
    }

    // Discount
    pub fn invoice_discount() -> Say {
        Say::Message("invoice-discount", vec![])
    }

    // { $n } × { $money }
    pub fn line_times(n: Number, money: Say) -> Say {
        Say::Message("line-times", vec![("n", Say::Number(n)), ("money", money)])
    }

    // Send
    pub fn invoice_send() -> Say {
        Say::Message("invoice-send", vec![])
    }

    // Send again
    pub fn invoice_send_again() -> Say {
        Say::Message("invoice-send-again", vec![])
    }

    // Send receipt
    pub fn invoice_send_receipt() -> Say {
        Say::Message("invoice-send-receipt", vec![])
    }

    // Page { $n } of { $all }. Tap it to turn.
    pub fn invoice_page(n: usize, all: usize) -> Say {
        Say::Message("invoice-page", vec![("n", Say::Count(n)), ("all", Say::Count(all))])
    }

    // { $how ->
    //         [cash] Cash
    //         [venmo] Venmo
    //         [check] Check
    //         [card] Card
    //         [transfer] Bank transfer
    //         [none] Not noted
    //        *[other] Another way
    //     }
    pub fn paid_how(how: &'static str) -> Say {
        Say::Message("paid-how", vec![("how", Say::Word(one_of(how, &["cash", "venmo", "check", "card", "transfer", "other", "none"])))])
    }

    // { $n ->
    //         [one] { $n } payment
    //        *[other] { $n } payments
    //     }
    pub fn payments(n: usize) -> Say {
        Say::Message("payments", vec![("n", Say::Count(n))])
    }

    // Piano work
    pub fn pay_work() -> Say {
        Say::Message("pay-work", vec![])
    }

    // { $money } and a tip of { $tip }
    pub fn pay_with_tip(money: Say, tip: Say) -> Say {
        Say::Message("pay-with-tip", vec![("money", money), ("tip", tip)])
    }

    // { $money } of it is tax
    pub fn pay_with_tax(money: Say) -> Say {
        Say::Message("pay-with-tax", vec![("money", money)])
    }

    // { $money } is still to pay after this.
    pub fn pay_rest(money: Say) -> Say {
        Say::Message("pay-rest", vec![("money", money)])
    }

    // That is { $money } more than is left.
    pub fn pay_too_much(money: Say) -> Say {
        Say::Message("pay-too-much", vec![("money", money)])
    }

    // No tip
    pub fn tip_none() -> Say {
        Say::Message("tip-none", vec![])
    }

    // Other
    pub fn tip_own() -> Say {
        Say::Message("tip-own", vec![])
    }

    // Don't ask
    pub fn tips_off() -> Say {
        Say::Message("tips-off", vec![])
    }

    // Tips
    pub fn tips_on() -> Say {
        Say::Message("tips-on", vec![])
    }

    // Exact
    pub fn cash_exact() -> Say {
        Say::Message("cash-exact", vec![])
    }

    // Give back { $money }
    pub fn cash_change(money: Say) -> Say {
        Say::Message("cash-change", vec![("money", money)])
    }

    // Venmo @{ $name }, { $money }
    pub fn venmo_to(name: &str, money: Say) -> Say {
        Say::Message("venmo-to", vec![("name", Say::Text(name.to_owned())), ("money", money)])
    }

    // Point your phone's camera here, or tap. Venmo opens with the amount filled in.
    pub fn venmo_scan() -> Say {
        Say::Message("venmo-scan", vec![])
    }

    // Please mark it as a purchase in Venmo.
    pub fn venmo_mark() -> Say {
        Say::Message("venmo-mark", vec![])
    }

    // Pay with Venmo:
    pub fn venmo_pay() -> Say {
        Say::Message("venmo-pay", vec![])
    }

    // Pay with Venmo, and please mark it as a purchase there:
    pub fn venmo_pay_marked() -> Say {
        Say::Message("venmo-pay-marked", vec![])
    }

    // Mark { $money } as paid
    pub fn pay_mark(money: Say) -> Say {
        Say::Message("pay-mark", vec![("money", money)])
    }

    // { $how }, { $money }
    pub fn pay_marked(money: Say, how: Say) -> Say {
        Say::Message("pay-marked", vec![("money", money), ("how", how)])
    }

    // Everything on this invoice is paid.
    pub fn pay_all_paid() -> Say {
        Say::Message("pay-all-paid", vec![])
    }

    // Given back, { $how }
    pub fn given_back(how: Say) -> Say {
        Say::Message("given-back", vec![("how", how)])
    }

    // tip of { $money }
    pub fn with_tip(money: Say) -> Say {
        Say::Message("with-tip", vec![("money", money)])
    }

    // Payment
    pub fn payment_in() -> Say {
        Say::Message("payment-in", vec![])
    }

    // Money given back
    pub fn payment_back() -> Say {
        Say::Message("payment-back", vec![])
    }

    // At most { $money }.
    pub fn refund_most(money: Say) -> Say {
        Say::Message("refund-most", vec![("money", money)])
    }

    // Mark { $money } as given back
    pub fn refund_mark(money: Say) -> Say {
        Say::Message("refund-mark", vec![("money", money)])
    }

    // Hello
    pub fn letter_hello() -> Say {
        Say::Message("letter-hello", vec![])
    }

    // Hello { $name }
    pub fn letter_hello_name(name: &str) -> Say {
        Say::Message("letter-hello-name", vec![("name", Say::Text(name.to_owned()))])
    }

    // { $hello }, here is invoice { $number } for { $money }, due on { $date }. Thank you!
    pub fn invoice_letter(hello: Say, number: &str, money: Say, date: f64) -> Say {
        Say::Message("invoice-letter", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, here is invoice { $number } for { $money }. Thank you!
    pub fn invoice_letter_no_date(hello: Say, number: &str, money: Say) -> Say {
        Say::Message("invoice-letter-no-date", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money)])
    }

    // { $hello }, here is your receipt for invoice { $number }, { $money } paid. Thank you!
    pub fn receipt_letter(hello: Say, number: &str, money: Say) -> Say {
        Say::Message("receipt-letter", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money)])
    }

    // Invoice { $number } from { $shop }
    pub fn invoice_subject(number: &str, shop: &str) -> Say {
        Say::Message("invoice-subject", vec![("number", Say::Text(number.to_owned())), ("shop", Say::Text(shop.to_owned()))])
    }

    // { $hello }, a short reminder that invoice { $number } for { $money } is due on { $date }.
    pub fn nudge_letter(hello: Say, number: &str, money: Say, date: f64) -> Say {
        Say::Message("nudge-letter", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, a short reminder that invoice { $number } for { $money } was due on { $date }.
    pub fn nudge_letter_late(hello: Say, number: &str, money: Say, date: f64) -> Say {
        Say::Message("nudge-letter-late", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, a short reminder that invoice { $number } for { $money } is still open.
    pub fn nudge_letter_no_date(hello: Say, number: &str, money: Say) -> Say {
        Say::Message("nudge-letter-no-date", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money)])
    }

    // { $standing }. You wrote on { $asked }.
    pub fn nudge_asked(standing: Say, asked: f64) -> Say {
        Say::Message("nudge-asked", vec![("standing", standing), ("asked", Say::Date(asked))])
    }

    // At once
    pub fn terms_at_once() -> Say {
        Say::Message("terms-at-once", vec![])
    }

    // { $n ->
    //         [one] { $n } day
    //        *[other] { $n } days
    //     }
    pub fn terms_days(n: usize) -> Say {
        Say::Message("terms-days", vec![("n", Say::Count(n))])
    }

    // { $year }
    pub fn earnings_year(year: &str) -> Say {
        Say::Message("earnings-year", vec![("year", Say::Text(year.to_owned()))])
    }

    // { $money } late
    pub fn earnings_of_which_late(money: Say) -> Say {
        Say::Message("earnings-of-which-late", vec![("money", money)])
    }

    // Everything is paid
    pub fn earnings_none_open() -> Say {
        Say::Message("earnings-none-open", vec![])
    }

    // None
    pub fn earnings_none_here() -> Say {
        Say::Message("earnings-none-here", vec![])
    }

    // Nothing found
    pub fn earnings_none_found() -> Say {
        Say::Message("earnings-none-found", vec![])
    }

    // Not paid yet
    pub fn money_reminder() -> Say {
        Say::Message("money-reminder", vec![])
    }

    // Tuning
    pub fn price_usual_badge() -> Say {
        Say::Message("price-usual-badge", vec![])
    }

    // { $period ->
    //         [month] This month
    //         [lastMonth] Last month
    //         [quarter] This quarter
    //         [year] This year
    //         [lastYear] Last year
    //        *[all] All of it
    //     }
    pub fn report_period(period: &'static str) -> Say {
        Say::Message("report-period", vec![("period", Say::Word(one_of(period, &["month", "lastMonth", "quarter", "year", "lastYear", "all"])))])
    }

    // { $month } { $year }
    pub fn report_month(month: Say, year: &str) -> Say {
        Say::Message("report-month", vec![("month", month), ("year", Say::Text(year.to_owned()))])
    }

    // { $period ->
    //         [month] { $money } the month before
    //         [quarter] { $money } the quarter before
    //        *[year] { $money } the year before
    //     }
    pub fn report_before(money: Say, period: &'static str) -> Say {
        Say::Message("report-before", vec![("money", money), ("period", Say::Word(one_of(period, &["month", "quarter", "year"])))])
    }

    // { $period ->
    //         [month] { $money } by this day a month before
    //         [quarter] { $money } by this day a quarter before
    //        *[year] { $money } by this day a year before
    //     }
    pub fn report_before_so_far(money: Say, period: &'static str) -> Say {
        Say::Message("report-before-so-far", vec![("money", money), ("period", Say::Word(one_of(period, &["month", "quarter", "year"])))])
    }

    // Work
    pub fn report_work() -> Say {
        Say::Message("report-work", vec![])
    }

    // Tips
    pub fn report_tips() -> Say {
        Say::Message("report-tips", vec![])
    }

    // Fees
    pub fn report_fees() -> Say {
        Say::Message("report-fees", vec![])
    }

    // Left after fees
    pub fn report_kept() -> Say {
        Say::Message("report-kept", vec![])
    }

    // Tax in it
    pub fn report_tax() -> Say {
        Say::Message("report-tax", vec![])
    }

    // { $n } ×
    pub fn report_count(n: Number) -> Say {
        Say::Message("report-count", vec![("n", Say::Number(n))])
    }

    // { $money } before tax, paid or not.
    pub fn report_invoiced(money: Say) -> Say {
        Say::Message("report-invoiced", vec![("money", money)])
    }

    // { $money } unpaid
    pub fn earnings_owed(money: Say) -> Say {
        Say::Message("earnings-owed", vec![("money", money)])
    }

    // Invoice
    pub fn invoice_word() -> Say {
        Say::Message("invoice-word", vec![])
    }

    // Receipt
    pub fn receipt_word() -> Say {
        Say::Message("receipt-word", vec![])
    }

    // Cancelled
    pub fn invoice_word_cancelled() -> Say {
        Say::Message("invoice-word-cancelled", vec![])
    }

    // Number
    pub fn invoice_fact_number() -> Say {
        Say::Message("invoice-fact-number", vec![])
    }

    // Date
    pub fn invoice_fact_date() -> Say {
        Say::Message("invoice-fact-date", vec![])
    }

    // Pay by
    pub fn invoice_fact_due() -> Say {
        Say::Message("invoice-fact-due", vec![])
    }

    // For
    pub fn invoice_to() -> Say {
        Say::Message("invoice-to", vec![])
    }

    // Piano
    pub fn invoice_piano() -> Say {
        Say::Message("invoice-piano", vec![])
    }

    // Serial number { $serial }
    pub fn invoice_serial(serial: &str) -> Say {
        Say::Message("invoice-serial", vec![("serial", Say::Text(serial.to_owned()))])
    }

    // What
    pub fn invoice_what() -> Say {
        Say::Message("invoice-what", vec![])
    }

    // Amount
    pub fn invoice_amount() -> Say {
        Say::Message("invoice-amount", vec![])
    }

    // Before tax
    pub fn invoice_before_tax() -> Say {
        Say::Message("invoice-before-tax", vec![])
    }

    // Tax, { $rate }
    pub fn invoice_tax(rate: Say) -> Say {
        Say::Message("invoice-tax", vec![("rate", rate)])
    }

    // Total
    pub fn invoice_total() -> Say {
        Say::Message("invoice-total", vec![])
    }

    // Paid
    pub fn invoice_paid_so_far() -> Say {
        Say::Message("invoice-paid-so-far", vec![])
    }

    // Still to pay
    pub fn invoice_left() -> Say {
        Say::Message("invoice-left", vec![])
    }

    // Paid too much
    pub fn invoice_too_much() -> Say {
        Say::Message("invoice-too-much", vec![])
    }

    // Given back
    pub fn invoice_given_back() -> Say {
        Say::Message("invoice-given-back", vec![])
    }

    // Tip, thank you
    pub fn tip_received() -> Say {
        Say::Message("tip-received", vec![])
    }

    // How to pay
    pub fn invoice_how_to_pay() -> Say {
        Say::Message("invoice-how-to-pay", vec![])
    }

    // Note
    pub fn invoice_note() -> Say {
        Say::Message("invoice-note", vec![])
    }

    // Invoice { $number } { $client }
    pub fn invoice_file(number: &str, client: &str) -> Say {
        Say::Message("invoice-file", vec![("number", Say::Text(number.to_owned())), ("client", Say::Text(client.to_owned()))])
    }

    // Estimate { $number }
    pub fn estimate_number(number: &str) -> Say {
        Say::Message("estimate-number", vec![("number", Say::Text(number.to_owned()))])
    }

    // Add to the estimate
    pub fn estimate_add() -> Say {
        Say::Message("estimate-add", vec![])
    }

    // Good until { $date }
    pub fn estimate_until(date: f64) -> Say {
        Say::Message("estimate-until", vec![("date", Say::Date(date))])
    }

    // Waiting for an answer
    pub fn estimate_waiting() -> Say {
        Say::Message("estimate-waiting", vec![])
    }

    // No answer by { $date }
    pub fn estimate_over(date: f64) -> Say {
        Say::Message("estimate-over", vec![("date", Say::Date(date))])
    }

    // Accepted { $date }
    pub fn estimate_accepted(date: f64) -> Say {
        Say::Message("estimate-accepted", vec![("date", Say::Date(date))])
    }

    // Declined { $date }
    pub fn estimate_declined(date: f64) -> Say {
        Say::Message("estimate-declined", vec![("date", Say::Date(date))])
    }

    // { $n ->
    //         [one] { $n } open
    //        *[other] { $n } open
    //     }
    pub fn estimates_open(n: usize) -> Say {
        Say::Message("estimates-open", vec![("n", Say::Count(n))])
    }

    // Estimate
    pub fn estimate_word() -> Say {
        Say::Message("estimate-word", vec![])
    }

    // Good until
    pub fn estimate_fact_until() -> Say {
        Say::Message("estimate-fact-until", vec![])
    }

    // Estimate { $number } { $client }
    pub fn estimate_file(number: &str, client: &str) -> Say {
        Say::Message("estimate-file", vec![("number", Say::Text(number.to_owned())), ("client", Say::Text(client.to_owned()))])
    }

    // Estimate { $number } from { $shop }
    pub fn estimate_subject(number: &str, shop: &str) -> Say {
        Say::Message("estimate-subject", vec![("number", Say::Text(number.to_owned())), ("shop", Say::Text(shop.to_owned()))])
    }

    // { $hello }, here is the estimate for { $money }, good until { $date }. Write back if you'd like me to go ahead.
    pub fn estimate_letter(hello: Say, money: Say, date: f64) -> Say {
        Say::Message("estimate-letter", vec![("hello", hello), ("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, here is the estimate for { $money }. Write back if you'd like me to go ahead.
    pub fn estimate_letter_no_date(hello: Say, money: Say) -> Say {
        Say::Message("estimate-letter-no-date", vec![("hello", hello), ("money", money)])
    }

    // Sent an estimate to { $client }
    pub fn did_estimate(client: &str) -> Say {
        Say::Message("did-estimate", vec![("client", Say::Text(client.to_owned()))])
    }

    // { $client } accepted an estimate
    pub fn did_estimate_accepted(client: &str) -> Say {
        Say::Message("did-estimate-accepted", vec![("client", Say::Text(client.to_owned()))])
    }

    // { $client } declined an estimate
    pub fn did_estimate_declined(client: &str) -> Say {
        Say::Message("did-estimate-declined", vec![("client", Say::Text(client.to_owned()))])
    }

    // Repeating invoice
    pub fn repeat_name() -> Say {
        Say::Message("repeat-name", vec![])
    }

    // Repeat this invoice
    pub fn repeat_this() -> Say {
        Say::Message("repeat-this", vec![])
    }

    // Open the repeating invoice
    pub fn repeat_open() -> Say {
        Say::Message("repeat-open", vec![])
    }

    // { $every ->
    //         [w1] Every week
    //         [w2] Every 2 weeks
    //         [m1] Every month
    //         [m2] Every 2 months
    //         [m3] Every 3 months
    //         [m6] Every 6 months
    //        *[m12] Every year
    //     }
    pub fn repeat_every(every: &'static str) -> Say {
        Say::Message("repeat-every", vec![("every", Say::Word(one_of(every, &["w1", "w2", "m1", "m2", "m3", "m6", "m12"])))])
    }

    // { $every }. { $standing }
    pub fn repeat_line(every: Say, standing: Say) -> Say {
        Say::Message("repeat-line", vec![("every", every), ("standing", standing)])
    }

    // Next on { $date }
    pub fn repeat_next(date: f64) -> Say {
        Say::Message("repeat-next", vec![("date", Say::Date(date))])
    }

    // Ready since { $date }
    pub fn repeat_ready(date: f64) -> Say {
        Say::Message("repeat-ready", vec![("date", Say::Date(date))])
    }

    // Stopped { $date }
    pub fn repeat_stopped(date: f64) -> Say {
        Say::Message("repeat-stopped", vec![("date", Say::Date(date))])
    }

    // Ended { $date }
    pub fn repeat_over(date: f64) -> Say {
        Say::Message("repeat-over", vec![("date", Say::Date(date))])
    }

    // Invoices ready to send
    pub fn repeat_reminder() -> Say {
        Say::Message("repeat-reminder", vec![])
    }

    // Payment plan
    pub fn payplan_title() -> Say {
        Say::Message("payplan-title", vec![])
    }

    // All at once
    pub fn payplan_whole() -> Say {
        Say::Message("payplan-whole", vec![])
    }

    // Deposit and rest
    pub fn payplan_deposit() -> Say {
        Say::Message("payplan-deposit", vec![])
    }

    // { $n ->
    //         [one] { $n } part
    //        *[other] { $n } parts
    //     }
    pub fn payplan_in_parts(n: usize) -> Say {
        Say::Message("payplan-in-parts", vec![("n", Say::Count(n))])
    }

    // Deposit
    pub fn payplan_deposit_name() -> Say {
        Say::Message("payplan-deposit-name", vec![])
    }

    // The rest
    pub fn payplan_rest() -> Say {
        Say::Message("payplan-rest", vec![])
    }

    // When accepted
    pub fn payplan_accepted() -> Say {
        Say::Message("payplan-accepted", vec![])
    }

    // { $n ->
    //         [one] { $n } day after accepting
    //        *[other] { $n } days after accepting
    //     }
    pub fn payplan_after(n: usize) -> Say {
        Say::Message("payplan-after", vec![("n", Say::Count(n))])
    }

    // Part { $n } of { $all }
    pub fn payplan_part(n: usize, all: usize) -> Say {
        Say::Message("payplan-part", vec![("n", Say::Count(n)), ("all", Say::Count(all))])
    }

    // Add to the invoice
    pub fn invoice_add() -> Say {
        Say::Message("invoice-add", vec![])
    }

    // Next { $money } due { $date }
    pub fn invoice_next_part(money: Say, date: f64) -> Say {
        Say::Message("invoice-next-part", vec![("money", money), ("date", Say::Date(date))])
    }

    // { $money } late since { $date }
    pub fn invoice_next_part_late(money: Say, date: f64) -> Say {
        Say::Message("invoice-next-part-late", vec![("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, here is invoice { $number } for { $money }. The next payment is { $part }, due on { $date }. Thank you!
    pub fn invoice_letter_parts(hello: Say, number: &str, money: Say, part: Say, date: f64) -> Say {
        Say::Message("invoice-letter-parts", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("part", part), ("date", Say::Date(date))])
    }

    // { $hello }, here is invoice { $number } for { $money }. The first payment of { $part } is due now. Thank you!
    pub fn invoice_letter_parts_now(hello: Say, number: &str, money: Say, part: Say) -> Say {
        Say::Message("invoice-letter-parts-now", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("part", part)])
    }

    // { $hello }, a short reminder that the next payment for invoice { $number }, { $money }, is due on { $date }.
    pub fn nudge_letter_part(hello: Say, number: &str, money: Say, date: f64) -> Say {
        Say::Message("nudge-letter-part", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("date", Say::Date(date))])
    }

    // { $hello }, a short reminder that { $money } for invoice { $number } was due on { $date }.
    pub fn nudge_letter_part_late(hello: Say, number: &str, money: Say, date: f64) -> Say {
        Say::Message("nudge-letter-part-late", vec![("hello", hello), ("number", Say::Text(number.to_owned())), ("money", money), ("date", Say::Date(date))])
    }

    // Date
    pub fn csv_day() -> Say {
        Say::Message("csv-day", vec![])
    }

    // Invoice
    pub fn csv_invoice() -> Say {
        Say::Message("csv-invoice", vec![])
    }

    // Client
    pub fn csv_client() -> Say {
        Say::Message("csv-client", vec![])
    }

    // Paid by
    pub fn csv_how() -> Say {
        Say::Message("csv-how", vec![])
    }

    // Amount
    pub fn csv_amount() -> Say {
        Say::Message("csv-amount", vec![])
    }

    // Tax in it
    pub fn csv_tax() -> Say {
        Say::Message("csv-tax", vec![])
    }

    // Currency
    pub fn csv_currency() -> Say {
        Say::Message("csv-currency", vec![])
    }

    // Tip
    pub fn csv_tip() -> Say {
        Say::Message("csv-tip", vec![])
    }

    // Fee
    pub fn csv_fee() -> Say {
        Say::Message("csv-fee", vec![])
    }

    // For
    pub fn csv_what() -> Say {
        Say::Message("csv-what", vec![])
    }

    // Note
    pub fn csv_note() -> Say {
        Say::Message("csv-note", vec![])
    }

    // Payments until { $day }
    pub fn csv_file(day: &str) -> Say {
        Say::Message("csv-file", vec![("day", Say::Text(day.to_owned()))])
    }

    // Payments { $first } to { $last }
    pub fn csv_file_span(first: &str, last: &str) -> Say {
        Say::Message("csv-file-span", vec![("first", Say::Text(first.to_owned())), ("last", Say::Text(last.to_owned()))])
    }

    // { $piano }. Tuned { $date }.
    pub fn due_line(piano: &str, date: f64) -> Say {
        Say::Message("due-line", vec![("piano", Say::Text(piano.to_owned())), ("date", Say::Date(date))])
    }

    // Hello { $name }, your piano was last tuned on { $date }, so it's due again. Would you like to set a time?
    pub fn due_letter(name: &str, date: f64) -> Say {
        Say::Message("due-letter", vec![("name", Say::Text(name.to_owned())), ("date", Say::Date(date))])
    }

    // Hello { $name }, your piano is due for a tuning. Would you like to set a time?
    pub fn due_letter_no_date(name: &str) -> Say {
        Say::Message("due-letter-no-date", vec![("name", Say::Text(name.to_owned()))])
    }

    // Due for a tuning
    pub fn due_reminder() -> Say {
        Say::Message("due-reminder", vec![])
    }

    // Your piano is due for a tuning
    pub fn due_subject() -> Say {
        Say::Message("due-subject", vec![])
    }

    // Send as a text
    pub fn due_send_text() -> Say {
        Say::Message("due-send-text", vec![])
    }

    // Send as an email
    pub fn due_send_email() -> Say {
        Say::Message("due-send-email", vec![])
    }

    // { $due } You wrote on { $asked }.
    pub fn due_asked(due: Say, asked: f64) -> Say {
        Say::Message("due-asked", vec![("due", due), ("asked", Say::Date(asked))])
    }

    // Written to
    pub fn due_asked_badge() -> Say {
        Say::Message("due-asked-badge", vec![])
    }

    // No
    pub fn due_not_later() -> Say {
        Say::Message("due-not-later", vec![])
    }

    // { $n ->
    //         [one] In a month
    //        *[other] In { $n } months
    //     }
    pub fn due_in_months(n: usize) -> Say {
        Say::Message("due-in-months", vec![("n", Say::Count(n))])
    }

    // Activity
    pub fn activity_everything() -> Say {
        Say::Message("activity-everything", vec![])
    }

    // Tuned { $piano }
    pub fn did_tune(piano: &str) -> Say {
        Say::Message("did-tune", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Visited { $piano }
    pub fn did_visit(piano: &str) -> Say {
        Say::Message("did-visit", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Self-check of { $piano }
    pub fn did_self_check(piano: &str) -> Say {
        Say::Message("did-self-check", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Added { $client }
    pub fn did_client_added(client: &str) -> Say {
        Say::Message("did-client-added", vec![("client", Say::Text(client.to_owned()))])
    }

    // Changed { $client }'s details
    pub fn did_client_changed(client: &str) -> Say {
        Say::Message("did-client-changed", vec![("client", Say::Text(client.to_owned()))])
    }

    // Deleted a client
    pub fn did_client_deleted() -> Say {
        Say::Message("did-client-deleted", vec![])
    }

    // Added { $piano }
    pub fn did_piano_added(piano: &str) -> Say {
        Say::Message("did-piano-added", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // { $piano } is now { $client }'s
    pub fn did_piano_filed(piano: &str, client: &str) -> Say {
        Say::Message("did-piano-filed", vec![("piano", Say::Text(piano.to_owned())), ("client", Say::Text(client.to_owned()))])
    }

    // Changed the details of { $piano }
    pub fn did_piano_changed(piano: &str) -> Say {
        Say::Message("did-piano-changed", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Wrote service notes for { $piano }
    pub fn did_note(piano: &str) -> Say {
        Say::Message("did-note", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Called { $client }
    pub fn did_call(client: &str) -> Say {
        Say::Message("did-call", vec![("client", Say::Text(client.to_owned()))])
    }

    // Wrote to { $client }
    pub fn did_write(client: &str) -> Say {
        Say::Message("did-write", vec![("client", Say::Text(client.to_owned()))])
    }

    // Reminded { $client } of a tuning
    pub fn did_remind(client: &str) -> Say {
        Say::Message("did-remind", vec![("client", Say::Text(client.to_owned()))])
    }

    // Put off the reminder for { $piano }
    pub fn did_put_off(piano: &str) -> Say {
        Say::Message("did-put-off", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Sent an invoice to { $client }
    pub fn did_invoice(client: &str) -> Say {
        Say::Message("did-invoice", vec![("client", Say::Text(client.to_owned()))])
    }

    // { $client } paid
    pub fn did_pay(client: &str) -> Say {
        Say::Message("did-pay", vec![("client", Say::Text(client.to_owned()))])
    }

    // Cancelled an invoice to { $client }
    pub fn did_cancel(client: &str) -> Say {
        Say::Message("did-cancel", vec![("client", Say::Text(client.to_owned()))])
    }

    // Asked { $client } for a payment
    pub fn did_ask_to_pay(client: &str) -> Say {
        Say::Message("did-ask-to-pay", vec![("client", Say::Text(client.to_owned()))])
    }

    // Gave money back to { $client }
    pub fn did_give_back(client: &str) -> Say {
        Say::Message("did-give-back", vec![("client", Say::Text(client.to_owned()))])
    }

    // Looked over { $piano }
    pub fn did_inspect(piano: &str) -> Say {
        Say::Message("did-inspect", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Took photos of { $piano }
    pub fn did_photo(piano: &str) -> Say {
        Say::Message("did-photo", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // a deleted client
    pub fn someone_deleted() -> Say {
        Say::Message("someone-deleted", vec![])
    }

    // { $n ->
    //         [one] { $n } client
    //        *[other] { $n } clients
    //     }
    pub fn clients_count(n: usize) -> Say {
        Say::Message("clients-count", vec![("n", Say::Count(n))])
    }

    // { $visits } for { $clients }, { $money } in all
    pub fn past_summary(visits: Say, clients: Say, money: Say) -> Say {
        Say::Message("past-summary", vec![("visits", visits), ("clients", clients), ("money", money)])
    }

    // { $visits } for { $clients }
    pub fn past_summary_free(visits: Say, clients: Say) -> Say {
        Say::Message("past-summary-free", vec![("visits", visits), ("clients", clients)])
    }

    // { $n ->
    //         [one] { $n } of these clients is in the app already, and the visits go there.
    //        *[other] { $n } of these clients are in the app already, and the visits go there.
    //     }
    pub fn past_known(n: usize) -> Say {
        Say::Message("past-known", vec![("n", Say::Count(n))])
    }

    // { $n ->
    //         [one] { $n } visit is in the app already and isn't added again.
    //        *[other] { $n } visits are in the app already and aren't added again.
    //     }
    pub fn past_here(n: usize) -> Say {
        Say::Message("past-here", vec![("n", Say::Count(n))])
    }

    // All of these visits are in the app already.
    pub fn past_all_here() -> Say {
        Say::Message("past-all-here", vec![])
    }

    // Left out: { $columns }.
    pub fn past_left_out(columns: Say) -> Say {
        Say::Message("past-left-out", vec![("columns", columns)])
    }

    // Already here
    pub fn past_here_badge() -> Say {
        Say::Message("past-here-badge", vec![])
    }

    // { $date }. { $what }
    pub fn past_line(date: Say, what: Say) -> Say {
        Say::Message("past-line", vec![("date", date), ("what", what)])
    }

    // Line { $n }
    pub fn past_line_number(n: usize) -> Say {
        Say::Message("past-line-number", vec![("n", Say::Count(n))])
    }

    // No date
    pub fn past_no_day() -> Say {
        Say::Message("past-no-day", vec![])
    }

    // “{ $text }” isn't a date
    pub fn past_bad_day(text: &str) -> Say {
        Say::Message("past-bad-day", vec![("text", Say::Text(text.to_owned()))])
    }

    // { $date } is still to come
    pub fn past_future(date: f64) -> Say {
        Say::Message("past-future", vec![("date", Say::Date(date))])
    }

    // No client's name
    pub fn past_no_client() -> Say {
        Say::Message("past-no-client", vec![])
    }

    // “{ $text }” isn't an amount
    pub fn past_bad_amount(text: &str) -> Say {
        Say::Message("past-bad-amount", vec![("text", Say::Text(text.to_owned()))])
    }

    // No visits found. The list needs a column with the date and one with the client's name.
    pub fn past_nothing() -> Say {
        Say::Message("past-nothing", vec![])
    }

    // This app can't read that file. Save it as CSV, or copy the cells and paste them here.
    pub fn past_not_text() -> Say {
        Say::Message("past-not-text", vec![])
    }

    // Add { $visits }
    pub fn past_add(visits: Say) -> Say {
        Say::Message("past-add", vec![("visits", visits)])
    }

    // { $n ->
    //         [one] { $n } visit is in the app now.
    //        *[other] { $n } visits are in the app now.
    //     }
    pub fn past_done(n: usize) -> Say {
        Say::Message("past-done", vec![("n", Say::Count(n))])
    }

    // This takes out { $visits }, with the clients, pianos, invoices and payments that came with them. Whatever you have worked on since stays.
    pub fn past_ask_undo(visits: Say) -> Say {
        Say::Message("past-ask-undo", vec![("visits", visits)])
    }

    // It is all out again.
    pub fn past_undone() -> Say {
        Say::Message("past-undone", vec![])
    }

    // { $n ->
    //         [one] It is out again, but for { $n } visit that you have worked on since.
    //        *[other] It is out again, but for { $n } visits that you have worked on since.
    //     }
    pub fn past_undone_but(n: usize) -> Say {
        Say::Message("past-undone-but", vec![("n", Say::Count(n))])
    }

    // Added { $visits } from a list
    pub fn did_bring_in(visits: Say) -> Say {
        Say::Message("did-bring-in", vec![("visits", visits)])
    }

    // { $column ->
    //         [day] date, day, visited, service date, visit date
    //         [client] customer, client, name, customer name, client name, bill to
    //         [charge] charge, price, amount, fee, total, cost, charged, paid, income
    //        *[note] notes, note, comments, comment, description, service, work, details, memo
    //     }
    pub fn past_headings(column: &'static str) -> Say {
        Say::Message("past-headings", vec![("column", Say::Word(one_of(column, &["day", "client", "charge", "note"])))])
    }

    // payment, paid, pay
    pub fn past_paid_words() -> Say {
        Say::Message("past-paid-words", vec![])
    }

    // { $how ->
    //         [cash] cash
    //         [venmo] venmo
    //         [check] check, cheque
    //         [card] card, credit, debit, visa, mastercard, amex
    //        *[transfer] transfer, zelle, ach, wire
    //     }
    pub fn past_way_words(how: &'static str) -> Say {
        Say::Message("past-way-words", vec![("how", Say::Word(one_of(how, &["cash", "venmo", "check", "card", "transfer"])))])
    }

    // tun, pitch raise
    pub fn past_tuning_words() -> Say {
        Say::Message("past-tuning-words", vec![])
    }

    // { $interval ->
    //         [third] Major third
    //         [sixth] Major sixth
    //         [tenth] Major tenth
    //         [seventeenth] Major seventeenth
    //         [fourth] Fourth
    //        *[fifth] Fifth
    //     }
    pub fn interval(interval: &'static str) -> Say {
        Say::Message("interval", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"])))])
    }

    // target { $cents }
    pub fn check_target(cents: Number) -> Say {
        Say::Message("check-target", vec![("cents", Say::Number(cents))])
    }

    // { $lower } with { $upper }, { $beats }
    pub fn check_interval(lower: u8, upper: u8, beats: Say) -> Say {
        Say::Message("check-interval", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper)), ("beats", beats)])
    }

    // { $lower } with { $upper }, { $beats }, heard { $heard }
    pub fn check_interval_heard(lower: u8, upper: u8, beats: Say, heard: Number) -> Say {
        Say::Message("check-interval-heard", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper)), ("beats", beats), ("heard", Say::Number(heard))])
    }

    // { $lower } with { $upper }, { $beats }, heard none
    pub fn check_interval_heard_none(lower: u8, upper: u8, beats: Say) -> Say {
        Say::Message("check-interval-heard-none", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper)), ("beats", beats)])
    }

    // { interval } { $lower } with { $upper }
    pub fn check_title(interval: &'static str, lower: u8, upper: u8) -> Say {
        Say::Message("check-title", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"]))), ("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // No interval below this key
    pub fn check_none() -> Say {
        Say::Message("check-none", vec![])
    }

    // Pick a higher key: these checks need another key below it.
    pub fn check_none_why() -> Say {
        Say::Message("check-none-why", vec![])
    }

    // These beats are too fast to time. Pick another interval.
    pub fn check_too_fast() -> Say {
        Say::Message("check-too-fast", vec![])
    }

    // Strike { $lower } and { $upper } together and let them ring for 2 seconds.
    pub fn check_strike(lower: u8, upper: u8) -> Say {
        Say::Message("check-strike", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // That was too short to time. Strike { $lower } and { $upper } again and let them ring.
    pub fn check_too_short(lower: u8, upper: u8) -> Say {
        Say::Message("check-too-short", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // none
    pub fn check_heard_none() -> Say {
        Say::Message("check-heard-none", vec![])
    }

    // Right. The { interval-inside } beats as this piano's curve asks.
    pub fn check_right(interval: &'static str) -> Say {
        Say::Message("check-right", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"])))])
    }

    // Too slow to time, and hardly any beat was expected: the { interval-inside } is about right.
    pub fn check_too_slow(interval: &'static str) -> Say {
        Say::Message("check-too-slow", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"])))])
    }

    // No clear beat, though { $beats } was expected. Strike both keys again, equally loud.
    pub fn check_no_beat(beats: Say) -> Say {
        Say::Message("check-no-beat", vec![("beats", beats)])
    }

    // { $much ->
    //         [little] A little { check-speed }
    //        *[much] Too { check-speed }
    //     }. The { interval-inside } is about { $cents } cents { check-width } than this piano's curve.
    pub fn check_off(much: &'static str, speed: &'static str, interval: &'static str, cents: Number, width: &'static str) -> Say {
        Say::Message("check-off", vec![("much", Say::Word(one_of(much, &["little", "much"]))), ("speed", Say::Word(one_of(speed, &["fast", "slow"]))), ("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"]))), ("cents", Say::Number(cents)), ("width", Say::Word(one_of(width, &["wider", "narrower"])))])
    }

    // { $verdict ->
    //         [right] Right
    //         [fast] Fast
    //         [slow] Slow
    //        *[none] No beat
    //     }
    pub fn check_verdict(verdict: &'static str) -> Say {
        Say::Message("check-verdict", vec![("verdict", Say::Word(one_of(verdict, &["right", "fast", "slow", "none"])))])
    }

    // { $lower } with { $upper }
    pub fn check_pair(lower: u8, upper: u8) -> Say {
        Say::Message("check-pair", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // { interval }, { $at }, { $heard } heard, { $expected } expected
    pub fn check_saved_detail(interval: &'static str, at: f64, heard: Say, expected: Say) -> Say {
        Say::Message("check-saved-detail", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"]))), ("at", Say::Time(at)), ("heard", heard), ("expected", expected)])
    }

    // Fewer than two beats fit in the ring, so this is rough.
    pub fn check_rough() -> Say {
        Say::Message("check-rough", vec![])
    }

    // { $kind ->
    //         [two-one] 2 to 1
    //         [four-two] 4 to 2
    //        *[six-three] 6 to 3
    //     }
    pub fn octave_type(kind: &'static str) -> Say {
        Say::Message("octave-type", vec![("kind", Say::Word(one_of(kind, &["two-one", "four-two", "six-three"])))])
    }

    // { $lower } to { $upper }
    pub fn octave_name(lower: u8, upper: u8) -> Say {
        Say::Message("octave-name", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // Octave { $lower } with { $upper }
    pub fn octave_heard(lower: u8, upper: u8) -> Say {
        Say::Message("octave-heard", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // two keys struck together, not logged as a strike
    pub fn octave_heard_why() -> Say {
        Say::Message("octave-heard-why", vec![])
    }

    // { $width ->
    //         [pure] { $give }, pure 2 to 1
    //         [wide] { $give }, wide of pure
    //        *[narrow] { $give }, narrow of pure
    //     }
    pub fn octave_width(give: Say, width: &'static str) -> Say {
        Say::Message("octave-width", vec![("give", give), ("width", Say::Word(one_of(width, &["pure", "wide", "narrow"])))])
    }

    // Not sure
    pub fn octave_unsure() -> Say {
        Say::Message("octave-unsure", vec![])
    }

    // First look
    pub fn octave_first_look() -> Say {
        Say::Message("octave-first-look", vec![])
    }

    // Settled
    pub fn octave_settled() -> Say {
        Say::Message("octave-settled", vec![])
    }

    // A pure { octave-type } octave
    pub fn octave_pure(kind: &'static str) -> Say {
        Say::Message("octave-pure", vec![("kind", Say::Word(one_of(kind, &["two-one", "four-two", "six-three"])))])
    }

    // Nearest to a { octave-type } octave, wide by { $beats }
    pub fn octave_nearest_wide(kind: &'static str, beats: Say) -> Say {
        Say::Message("octave-nearest-wide", vec![("kind", Say::Word(one_of(kind, &["two-one", "four-two", "six-three"]))), ("beats", beats)])
    }

    // Nearest to a { octave-type } octave, narrow by { $beats }
    pub fn octave_nearest_narrow(kind: &'static str, beats: Say) -> Say {
        Say::Message("octave-nearest-narrow", vec![("kind", Say::Word(one_of(kind, &["two-one", "four-two", "six-three"]))), ("beats", beats)])
    }

    // { $nearest }, just as this piano's curve asks.
    pub fn octave_verdict_right(nearest: Say) -> Say {
        Say::Message("octave-verdict-right", vec![("nearest", nearest)])
    }

    // { $nearest }, { $cents } cents { check-width } than this piano's curve asks.
    pub fn octave_verdict(nearest: Say, cents: Number, width: &'static str) -> Say {
        Say::Message("octave-verdict", vec![("nearest", nearest), ("cents", Say::Number(cents)), ("width", Say::Word(one_of(width, &["wider", "narrower"])))])
    }

    // { octave-pair-lower } of { $lower } with { octave-pair-upper } of { $upper }
    pub fn octave_pair(a: usize, lower: u8, b: usize, upper: u8) -> Say {
        Say::Message("octave-pair", vec![("a", Say::Count(a)), ("lower", Say::Key(lower)), ("b", Say::Count(b)), ("upper", Say::Key(upper))])
    }

    // { $cents } c, { $beats }
    pub fn octave_pair_off(cents: Number, beats: Say) -> Say {
        Say::Message("octave-pair-off", vec![("cents", Say::Number(cents)), ("beats", beats)])
    }

    // Nearest
    pub fn octave_pair_nearest() -> Say {
        Say::Message("octave-pair-nearest", vec![])
    }

    // Width
    pub fn octave_guide_width() -> Say {
        Say::Message("octave-guide-width", vec![])
    }

    // How many cents wide or narrow it is, and whether this piano's curve asks for more or less
    pub fn octave_guide_width_about() -> Say {
        Say::Message("octave-guide-width.about", vec![])
    }

    // Matching partials
    pub fn octave_guide_type() -> Say {
        Say::Message("octave-guide-type", vec![])
    }

    // Which kind of octave it is nearest to, such as 2 to 1 or 4 to 2
    pub fn octave_guide_type_about() -> Say {
        Say::Message("octave-guide-type.about", vec![])
    }

    // Beats
    pub fn octave_guide_beats() -> Say {
        Say::Message("octave-guide-beats", vec![])
    }

    // How fast the two keys beat against each other, as a number and as a wave
    pub fn octave_guide_beats_about() -> Say {
        Say::Message("octave-guide-beats.about", vec![])
    }

    // Tuned { $date }
    pub fn client_tuned(date: f64) -> Say {
        Say::Message("client-tuned", vec![("date", Say::Date(date))])
    }

    // Heard { $date }
    pub fn client_heard(date: f64) -> Say {
        Say::Message("client-heard", vec![("date", Say::Date(date))])
    }

    // { $date }, self-check
    pub fn client_visit_check(date: f64) -> Say {
        Say::Message("client-visit-check", vec![("date", Say::Date(date))])
    }

    // { $date }, this visit
    pub fn client_visit_now(date: f64) -> Say {
        Say::Message("client-visit-now", vec![("date", Say::Date(date))])
    }

    // Average distance from the curve
    pub fn client_average() -> Say {
        Say::Message("client-average", vec![])
    }

    // before tuning
    pub fn client_average_before() -> Say {
        Say::Message("client-average-before", vec![])
    }

    // was { $cents }
    pub fn client_average_was(cents: Number) -> Say {
        Say::Message("client-average-was", vec![("cents", Say::Number(cents))])
    }

    // keys within { $cents } cents
    pub fn client_within(cents: Number) -> Say {
        Say::Message("client-within", vec![("cents", Say::Number(cents))])
    }

    // keys within { $cents } cents, was { $before }
    pub fn client_within_was(cents: Number, before: usize) -> Say {
        Say::Message("client-within-was", vec![("cents", Say::Number(cents)), ("before", Say::Count(before))])
    }

    // keys with a clean unison
    pub fn client_clean() -> Say {
        Say::Message("client-clean", vec![])
    }

    // keys with a clean unison, was { $before }
    pub fn client_clean_was(before: usize) -> Say {
        Say::Message("client-clean-was", vec![("before", Say::Count(before))])
    }

    // Stop
    pub fn client_stop() -> Say {
        Say::Message("client-stop", vec![])
    }

    // Play all
    pub fn client_play_all() -> Say {
        Say::Message("client-play-all", vec![])
    }

    // Tap a key to hear it
    pub fn client_tap() -> Say {
        Say::Message("client-tap", vec![])
    }

    // { $key }: { $before } before, { $after } after
    pub fn client_key_both(key: u8, before: Number, after: Number) -> Say {
        Say::Message("client-key-both", vec![("key", Say::Key(key)), ("before", Say::Number(before)), ("after", Say::Number(after))])
    }

    // { $key }: { $before } before
    pub fn client_key_before(key: u8, before: Number) -> Say {
        Say::Message("client-key-before", vec![("key", Say::Key(key)), ("before", Say::Number(before))])
    }

    // { $key }: { $after } after
    pub fn client_key_after(key: u8, after: Number) -> Say {
        Say::Message("client-key-after", vec![("key", Say::Key(key)), ("after", Say::Number(after))])
    }

    // { $key } wasn't recorded
    pub fn client_key_none(key: u8) -> Say {
        Say::Message("client-key-none", vec![("key", Say::Key(key))])
    }

    // Piano self-check
    pub fn self_check_title() -> Say {
        Say::Message("self-check-title", vec![])
    }

    // Press this key firmly once and let it ring.
    pub fn self_check_press() -> Say {
        Say::Message("self-check-press", vec![])
    }

    // Skipped. Press this key firmly once and let it ring.
    pub fn self_check_skipped() -> Say {
        Say::Message("self-check-skipped", vec![])
    }

    // Thank you, that's all the keys.
    pub fn self_check_all() -> Say {
        Say::Message("self-check-all", vec![])
    }

    // That sounded like { $heard }. Press the lit key, { $wanted }.
    pub fn self_check_other_key(heard: u8, wanted: u8) -> Say {
        Say::Message("self-check-other-key", vec![("heard", Say::Key(heard)), ("wanted", Say::Key(wanted))])
    }

    // That wasn't clear. Press the lit key once, firmly, and let it ring.
    pub fn self_check_not_clear() -> Say {
        Say::Message("self-check-not-clear", vec![])
    }

    // Heard it, but not clearly enough. Press it again and let it ring.
    pub fn self_check_again() -> Say {
        Say::Message("self-check-again", vec![])
    }

    // Got { $key }. Now the next lit key.
    pub fn self_check_got(key: u8) -> Say {
        Say::Message("self-check-got", vec![("key", Say::Key(key))])
    }

    // Tap Listen, then press the lit key.
    pub fn self_check_listen() -> Say {
        Say::Message("self-check-listen", vec![])
    }

    // Key { $n } of { $of }
    pub fn self_check_progress(n: usize, of: usize) -> Say {
        Say::Message("self-check-progress", vec![("n", Say::Count(n)), ("of", Say::Count(of))])
    }

    // { $key ->
    //         [c1] The C three octaves below middle C
    //         [c2] The C two octaves below middle C
    //         [c3] The C below middle C
    //         [a3] The A just below middle C
    //         [c4] Middle C
    //         [a4] The A just above middle C
    //         [c5] The C above middle C
    //         [c6] The C two octaves above middle C
    //        *[c7] The C three octaves above middle C
    //     }
    pub fn self_check_where(key: &'static str) -> Say {
        Say::Message("self-check-where", vec![("key", Say::Word(one_of(key, &["c1", "c2", "c3", "a3", "c4", "a4", "c5", "c6", "c7"])))])
    }

    // Thank you. { $near } of { $of } keys are within { $cents } cents.
    pub fn self_check_result(near: usize, of: usize, cents: Number) -> Say {
        Say::Message("self-check-result", vec![("near", Say::Count(near)), ("of", Say::Count(of)), ("cents", Say::Number(cents))])
    }

    // No key moved since the last tuning.
    pub fn self_check_none_moved() -> Say {
        Say::Message("self-check-none-moved", vec![])
    }

    // Moved since the last tuning: { $keys }.
    pub fn self_check_moved(keys: Vec<Say>) -> Say {
        Say::Message("self-check-moved", vec![("keys", Say::List(keys))])
    }

    // from its target
    pub fn self_check_off() -> Say {
        Say::Message("self-check-off", vec![])
    }

    // from its target, { $cents } since the last tuning
    pub fn self_check_off_moved(cents: Number) -> Say {
        Say::Message("self-check-off-moved", vec![("cents", Say::Number(cents))])
    }

    // Moved
    pub fn self_check_moved_badge() -> Say {
        Say::Message("self-check-moved-badge", vec![])
    }

    // Your client's self-check from { $day }: { $near } of { $of } keys are within { $cents } cents.
    pub fn self_check_opened(day: f64, near: usize, of: usize, cents: Number) -> Say {
        Say::Message("self-check-opened", vec![("day", Say::Day(day)), ("near", Say::Count(near)), ("of", Say::Count(of)), ("cents", Say::Number(cents))])
    }

    // That self-check is here already.
    pub fn self_check_here_already() -> Say {
        Say::Message("self-check-here-already", vec![])
    }

    // That file isn't a self-check. Ask for the one the app makes when the last key is done.
    pub fn self_check_no_file() -> Say {
        Say::Message("self-check-no-file", vec![])
    }

    // flat
    pub fn drawing_flat() -> Say {
        Say::Message("drawing-flat", vec![])
    }

    // sharp
    pub fn drawing_sharp() -> Say {
        Say::Message("drawing-sharp", vec![])
    }

    // now
    pub fn drawing_now() -> Say {
        Say::Message("drawing-now", vec![])
    }

    // { $seconds } s ago
    pub fn drawing_seconds_ago(seconds: Number) -> Say {
        Say::Message("drawing-seconds-ago", vec![("seconds", Say::Number(seconds))])
    }

    // quiet
    pub fn drawing_quiet() -> Say {
        Say::Message("drawing-quiet", vec![])
    }

    // good
    pub fn drawing_good() -> Say {
        Say::Message("drawing-good", vec![])
    }

    // too loud
    pub fn drawing_loud() -> Say {
        Say::Message("drawing-loud", vec![])
    }

    // wound
    pub fn drawing_wound() -> Say {
        Say::Message("drawing-wound", vec![])
    }

    // plain
    pub fn drawing_plain() -> Say {
        Say::Message("drawing-plain", vec![])
    }

    // curve
    pub fn drawing_curve() -> Say {
        Say::Message("drawing-curve", vec![])
    }

    // expected
    pub fn drawing_expected() -> Say {
        Say::Message("drawing-expected", vec![])
    }

    // 2× fast
    pub fn drawing_twice_as_fast() -> Say {
        Say::Message("drawing-twice-as-fast", vec![])
    }

    // ½ as fast
    pub fn drawing_half_as_fast() -> Say {
        Say::Message("drawing-half-as-fast", vec![])
    }

    // 0/s
    pub fn drawing_no_beats() -> Say {
        Say::Message("drawing-no-beats", vec![])
    }

    // { $ms } ms
    pub fn drawing_milliseconds(ms: Number) -> Say {
        Say::Message("drawing-milliseconds", vec![("ms", Say::Number(ms))])
    }

    // { $k }k
    pub fn drawing_thousands(k: Number) -> Say {
        Say::Message("drawing-thousands", vec![("k", Say::Number(k))])
    }

    // Each strike lands here, and the line follows the pin
    pub fn drawing_trace_empty() -> Say {
        Say::Message("drawing-trace-empty", vec![])
    }

    // Strike a key to see its strings beat
    pub fn drawing_beats_empty() -> Say {
        Say::Message("drawing-beats-empty", vec![])
    }

    // Strike the key again to see its beats
    pub fn drawing_beats_empty_key() -> Say {
        Say::Message("drawing-beats-empty-key", vec![])
    }

    // The time each key takes shows up here as you tune
    pub fn drawing_time_empty() -> Say {
        Say::Message("drawing-time-empty", vec![])
    }

    // Payments show up here, month by month
    pub fn drawing_earnings_empty() -> Say {
        Say::Message("drawing-earnings-empty", vec![])
    }

    // No checks yet
    pub fn drawing_checks_empty() -> Say {
        Say::Message("drawing-checks-empty", vec![])
    }

    // No strikes in this visit
    pub fn drawing_client_empty() -> Say {
        Say::Message("drawing-client-empty", vec![])
    }

    // Sweep the piano before you tune it
    pub fn drawing_last_empty() -> Say {
        Say::Message("drawing-last-empty", vec![])
    }

    // No sound yet
    pub fn drawing_spectrum_empty() -> Say {
        Say::Message("drawing-spectrum-empty", vec![])
    }

    // The partials of a strike show here
    pub fn drawing_partials_empty() -> Say {
        Say::Message("drawing-partials-empty", vec![])
    }

    // No partials were read
    pub fn drawing_partials_none() -> Say {
        Say::Message("drawing-partials-none", vec![])
    }

    // Follow the language
    pub fn key_names_auto() -> Say {
        Say::Message("key-names-auto", vec![])
    }

    // { $c } { $d } { $e } { $f } { $g } { $a } { $b }
    pub fn key_names_row(c: &str, d: &str, e: &str, f: &str, g: &str, a: &str, b: &str) -> Say {
        Say::Message("key-names-row", vec![("c", Say::Text(c.to_owned())), ("d", Say::Text(d.to_owned())), ("e", Say::Text(e.to_owned())), ("f", Say::Text(f.to_owned())), ("g", Say::Text(g.to_owned())), ("a", Say::Text(a.to_owned())), ("b", Say::Text(b.to_owned()))])
    }

    // Follow the device
    pub fn language_auto() -> Say {
        Say::Message("language-auto", vec![])
    }

    // Octave blend
    pub fn curve_blend() -> Say {
        Say::Message("curve-blend", vec![])
    }

    // octave blend
    pub fn curve_blend_inside() -> Say {
        Say::Message("curve-blend.inside", vec![])
    }

    // Works outward from { KEY("A4") } in octaves: 6:3 and wider in the bass, 4:2 in the middle, easing to 2:1 at the top.
    pub fn curve_blend_about() -> Say {
        Say::Message("curve-blend.about", vec![])
    }

    // Many intervals at once
    pub fn curve_interval_weighted() -> Say {
        Say::Message("curve-interval-weighted", vec![])
    }

    // many intervals at once
    pub fn curve_interval_weighted_inside() -> Say {
        Say::Message("curve-interval-weighted.inside", vec![])
    }

    // Finds the best compromise between octaves, twelfths, double octaves, fifths and fourths over the whole piano at once.
    pub fn curve_interval_weighted_about() -> Say {
        Say::Message("curve-interval-weighted.about", vec![])
    }

    // Pure twelfths
    pub fn curve_pure_twelfths() -> Say {
        Say::Message("curve-pure-twelfths", vec![])
    }

    // pure twelfths
    pub fn curve_pure_twelfths_inside() -> Say {
        Say::Message("curve-pure-twelfths.inside", vec![])
    }

    // Makes every octave and a fifth still. Octaves come out slightly wide and the piano sounds open.
    pub fn curve_pure_twelfths_about() -> Say {
        Say::Message("curve-pure-twelfths.about", vec![])
    }

    // A mix for each register
    pub fn curve_register_mix() -> Say {
        Say::Message("curve-register-mix", vec![])
    }

    // A mix for each register
    pub fn curve_register_mix_inside() -> Say {
        Say::Message("curve-register-mix.inside", vec![])
    }

    // Sets { KEY("A3") } to { KEY("A4") } first, then each key outward from two or three intervals, with a different mix in the bass, middle and treble.
    pub fn curve_register_mix_about() -> Say {
        Say::Message("curve-register-mix.about", vec![])
    }

    // Six A's
    pub fn curve_six_as() -> Say {
        Say::Message("curve-six-as", vec![])
    }

    // six A's
    pub fn curve_six_as_inside() -> Say {
        Say::Message("curve-six-as.inside", vec![])
    }

    // Builds the tuning from the A's alone and fills in the keys between them. Quick to measure, but only as good as those few readings.
    pub fn curve_six_as_about() -> Say {
        Say::Message("curve-six-as.about", vec![])
    }

    // Two intervals
    pub fn curve_two_intervals() -> Say {
        Say::Message("curve-two-intervals", vec![])
    }

    // two intervals
    pub fn curve_two_intervals_inside() -> Say {
        Say::Message("curve-two-intervals.inside", vec![])
    }

    // The smoothest curve that keeps 6:3 octaves still at the bottom and double octaves still at the top.
    pub fn curve_two_intervals_about() -> Say {
        Say::Message("curve-two-intervals.about", vec![])
    }

    // Least roughness
    pub fn curve_least_roughness() -> Say {
        Say::Message("curve-least-roughness", vec![])
    }

    // least roughness
    pub fn curve_least_roughness_inside() -> Say {
        Say::Message("curve-least-roughness.inside", vec![])
    }

    // Makes each octave as wide as sounds smoothest, going by how loud this piano's own partials are.
    pub fn curve_least_roughness_about() -> Say {
        Say::Message("curve-least-roughness.about", vec![])
    }

    // Tightest partials
    pub fn curve_lowest_entropy() -> Say {
        Say::Message("curve-lowest-entropy", vec![])
    }

    // tightest partials
    pub fn curve_lowest_entropy_inside() -> Say {
        Say::Message("curve-lowest-entropy.inside", vec![])
    }

    // Moves every key by small steps until the partials of the whole piano line up as tightly as they can. Takes a moment to work out.
    pub fn curve_lowest_entropy_about() -> Say {
        Say::Message("curve-lowest-entropy.about", vec![])
    }

    // Equal temperament, no stretch
    pub fn curve_table_none() -> Say {
        Say::Message("curve-table-none", vec![])
    }

    // Every key at its calculated pitch. The same for every piano, whatever its strings.
    pub fn curve_table_none_about() -> Say {
        Say::Message("curve-table-none.about", vec![])
    }

    // Light stretch table
    pub fn curve_table_light() -> Say {
        Say::Message("curve-table-light", vec![])
    }

    // Treble 12 cents sharp and bass 8 cents flat at the ends. The same for every piano.
    pub fn curve_table_light_about() -> Say {
        Say::Message("curve-table-light.about", vec![])
    }

    // Medium stretch table
    pub fn curve_table_medium() -> Say {
        Say::Message("curve-table-medium", vec![])
    }

    // Twice the light table. The same for every piano.
    pub fn curve_table_medium_about() -> Say {
        Say::Message("curve-table-medium.about", vec![])
    }

    // No targets from this piano yet, so these are for a typical one.
    pub fn curves_typical() -> Say {
        Say::Message("curves-typical", vec![])
    }

    // { $count ->
    //         [one] From { $count } measured key; the heavy line is in use.
    //        *[other] From { $count } measured keys; the heavy line is in use.
    //     }
    pub fn curves_from(count: usize) -> Say {
        Say::Message("curves-from", vec![("count", Say::Count(count))])
    }

    // { $asked } can't be worked out for these strings, so the targets come from the { $used }.
    pub fn curves_cannot(asked: Say, used: Say) -> Say {
        Say::Message("curves-cannot", vec![("asked", asked), ("used", used)])
    }

    // The methods differ most at { $key }, by { $cents } cents.
    pub fn curves_differ(key: u8, cents: Number) -> Say {
        Say::Message("curves-differ", vec![("key", Say::Key(key)), ("cents", Say::Number(cents))])
    }

    // This sweep lies nearest to "{ $title }", { $cents } cents away on average.
    pub fn curves_nearest(title: Say, cents: Number) -> Say {
        Say::Message("curves-nearest", vec![("title", title), ("cents", Say::Number(cents))])
    }

    // { $keys } from the before pass of this visit
    pub fn curves_sweep_before(keys: Say) -> Say {
        Say::Message("curves-sweep-before", vec![("keys", keys)])
    }

    // { $keys } from the after pass of this visit
    pub fn curves_sweep_after(keys: Say) -> Say {
        Say::Message("curves-sweep-after", vec![("keys", keys)])
    }

    // Two smooth lines
    pub fn keyboard_fit_lines() -> Say {
        Say::Message("keyboard-fit-lines", vec![])
    }

    // Draws one smooth line through the wound strings and one through the plain strings. Works from a few keys, and one bad reading can't bend it far.
    pub fn keyboard_fit_lines_about() -> Say {
        Say::Message("keyboard-fit-lines.about", vec![])
    }

    // Follow the readings
    pub fn keyboard_fit_readings() -> Say {
        Say::Message("keyboard-fit-readings", vec![])
    }

    // Starts from the two smooth lines, then follows what this piano's own strings show on each side of the break. Best after a full sweep.
    pub fn keyboard_fit_readings_about() -> Say {
        Say::Message("keyboard-fit-readings.about", vec![])
    }

    // Each string its own
    pub fn keyboard_fit_own() -> Say {
        Say::Message("keyboard-fit-own", vec![])
    }

    // Every key you struck keeps its own reading, and the rest are filled in from their neighbours. A bad reading stays in, so strike with care.
    pub fn keyboard_fit_own_about() -> Say {
        Say::Message("keyboard-fit-own.about", vec![])
    }

    // The curve is locked, so this moves no target until you unlock it.
    pub fn fit_locked() -> Say {
        Say::Message("fit-locked", vec![])
    }

    // Worth striking, because their neighbours don't settle them: { $keys }.
    pub fn fit_worth_striking(keys: Vec<Say>) -> Say {
        Say::Message("fit-worth-striking", vec![("keys", Say::Series(keys))])
    }

    // Safe to skip: { $keys }.
    pub fn fit_safe_to_skip(keys: Vec<Say>) -> Say {
        Say::Message("fit-safe-to-skip", vec![("keys", Say::Series(keys))])
    }

    // Weighted line
    pub fn string_fit_weighted() -> Say {
        Say::Message("string-fit-weighted", vec![])
    }

    // Uses every partial it heard, trusts the clear ones most and leaves out any that don't fit the string.
    pub fn string_fit_weighted_about() -> Say {
        Say::Message("string-fit-weighted.about", vec![])
    }

    // Straightest line
    pub fn string_fit_straightest() -> Say {
        Say::Message("string-fit-straightest", vec![])
    }

    // Finds the string that most of the partials agree on, so one or two false ones hardly matter.
    pub fn string_fit_straightest_about() -> Say {
        Say::Message("string-fit-straightest.about", vec![])
    }

    // Longer listen at the top
    pub fn string_fit_longer() -> Say {
        Say::Message("string-fit-longer", vec![])
    }

    // Like the weighted line, but from { KEY("C6") } up it listens to more of each ring. Repeat strikes of the top strings then agree better.
    pub fn string_fit_longer_about() -> Say {
        Say::Message("string-fit-longer.about", vec![])
    }

    // Middle of all pairs
    pub fn string_fit_pairs() -> Say {
        Say::Message("string-fit-pairs", vec![])
    }

    // Works out the stiffness from every pair of partials and takes the middle answer.
    pub fn string_fit_pairs_about() -> Say {
        Say::Message("string-fit-pairs.about", vec![])
    }

    // { $title } (recommended)
    pub fn recommended(title: Say) -> Say {
        Say::Message("recommended", vec![("title", title)])
    }

    // Equal
    pub fn temperament_equal() -> Say {
        Say::Message("temperament-equal", vec![])
    }

    // any, and nearly all since 1900
    pub fn temperament_equal_music() -> Say {
        Say::Message("temperament-equal.music", vec![])
    }

    // Every key sounds alike, as players expect. Use it unless someone asks for another. Experts date its start on pianos anywhere from about 1835 to after 1900.
    pub fn temperament_equal_about() -> Say {
        Say::Message("temperament-equal.about", vec![])
    }

    // Koval 1.3
    pub fn temperament_koval() -> Say {
        Say::Message("temperament-koval", vec![])
    }

    // Modern, by Ron Koval. It stays within 1.3 cents of equal, so most players won't notice that plain keys such as { KEY("C") } and { KEY("G") } are slightly calmer.
    pub fn temperament_koval_about() -> Say {
        Say::Message("temperament-koval.about", vec![])
    }

    // Moore
    pub fn temperament_moore() -> Say {
        Say::Message("temperament-moore", vec![])
    }

    // about 1850 to 1900
    pub fn temperament_moore_music() -> Say {
        Say::Message("temperament-moore.music", vec![])
    }

    // How a tuner at Moore and Moore in London left a piano in 1885. Plain keys are a little warmer, and far ones have a little more edge.
    pub fn temperament_moore_about() -> Say {
        Say::Message("temperament-moore.about", vec![])
    }

    // EBVT III
    pub fn temperament_ebvt() -> Say {
        Say::Message("temperament-ebvt", vec![])
    }

    // Modern, by Bill Bremmer, in the Victorian style. Thirds are calmer around { KEY("C") } and busier around { KEY("F♯") }. For players who like to hear keys differ.
    pub fn temperament_ebvt_about() -> Say {
        Say::Message("temperament-ebvt.about", vec![])
    }

    // Coleman 11
    pub fn temperament_coleman() -> Say {
        Say::Message("temperament-coleman", vec![])
    }

    // Modern, by Jim Coleman, close to how Broadwood tuned in 1885. Plain keys sound sweeter, and every key can be played. Recorded with Grieg.
    pub fn temperament_coleman_about() -> Say {
        Say::Message("temperament-coleman.about", vec![])
    }

    // Broadwood's Best
    pub fn temperament_broadwood() -> Say {
        Say::Message("temperament-broadwood", vec![])
    }

    // about 1850 to 1900
    pub fn temperament_broadwood_music() -> Say {
        Say::Message("temperament-broadwood.music", vec![])
    }

    // How one of Broadwood's best tuners in London left a piano in 1885. They called it equal, yet plain keys came out warmer than far ones.
    pub fn temperament_broadwood_about() -> Say {
        Say::Message("temperament-broadwood.about", vec![])
    }

    // Young no. 1
    pub fn temperament_young_1() -> Say {
        Say::Message("temperament-young-1", vec![])
    }

    // about 1780 to 1830
    pub fn temperament_young_1_music() -> Say {
        Say::Message("temperament-young-1.music", vec![])
    }

    // Plain keys are calm, and keys with many sharps or flats are bright. Proposed by Thomas Young in 1799. It never caught on then, but has been recorded with Beethoven.
    pub fn temperament_young_1_about() -> Say {
        Say::Message("temperament-young-1.about", vec![])
    }

    // Young no. 2
    pub fn temperament_young_2() -> Say {
        Say::Message("temperament-young-2", vec![])
    }

    // about 1700 to 1830
    pub fn temperament_young_2_music() -> Say {
        Say::Message("temperament-young-2.music", vec![])
    }

    // Young's simpler version, almost the same as Vallotti. The colour changes clearly from key to key, and every key can be played.
    pub fn temperament_young_2_about() -> Say {
        Say::Message("temperament-young-2.about", vec![])
    }

    // Vallotti
    pub fn temperament_vallotti() -> Say {
        Say::Message("temperament-vallotti", vec![])
    }

    // about 1700 to 1800
    pub fn temperament_vallotti_music() -> Say {
        Say::Message("temperament-vallotti.music", vec![])
    }

    // Calm around { KEY("F") } and { KEY("C") }, bright in the far keys, and every key can be played. Common for Baroque music today, though few seem to have used it back then.
    pub fn temperament_vallotti_about() -> Say {
        Say::Message("temperament-vallotti.about", vec![])
    }

    // Kirnberger III
    pub fn temperament_kirnberger() -> Say {
        Say::Message("temperament-kirnberger", vec![])
    }

    // about 1750 to 1800
    pub fn temperament_kirnberger_music() -> Say {
        Say::Message("temperament-kirnberger.music", vec![])
    }

    // { KEY("C") } to { KEY("E") } is a pure third, and the far keys are strong. For music in few sharps or flats. Kirnberger studied with Bach, which doesn't show that Bach used it.
    pub fn temperament_kirnberger_about() -> Say {
        Say::Message("temperament-kirnberger.about", vec![])
    }

    // Werckmeister III
    pub fn temperament_werckmeister() -> Say {
        Say::Message("temperament-werckmeister", vec![])
    }

    // about 1690 to 1750
    pub fn temperament_werckmeister_music() -> Say {
        Say::Message("temperament-werckmeister.music", vec![])
    }

    // Plain keys are calm and far ones are harsh. Published in 1691 for organs, and used today for Bach and the generation before him.
    pub fn temperament_werckmeister_about() -> Say {
        Say::Message("temperament-werckmeister.about", vec![])
    }

    // Quarter-comma meantone
    pub fn temperament_meantone() -> Say {
        Say::Message("temperament-meantone", vec![])
    }

    // about 1500 to 1700
    pub fn temperament_meantone_music() -> Say {
        Say::Message("temperament-meantone.music", vec![])
    }

    // Eight pure thirds, but keys such as { KEY("F♯") } and { KEY("C♯") } major can't be used. For Renaissance and early Baroque music. English organs kept it into the 1800s.
    pub fn temperament_meantone_about() -> Say {
        Say::Message("temperament-meantone.about", vec![])
    }

    // Sixth-comma meantone
    pub fn temperament_sixth_comma() -> Say {
        Say::Message("temperament-sixth-comma", vec![])
    }

    // Music: { $years }
    //     { $about }
    pub fn temperament_detail(years: Say, about: Say) -> Say {
        Say::Message("temperament-detail", vec![("years", years), ("about", about)])
    }

    // any, with no period of its own
    pub fn temperament_any_music() -> Say {
        Say::Message("temperament-any-music", vec![])
    }

    // Every key sounds alike. The usual choice.
    pub fn temperament_text_equal() -> Say {
        Say::Message("temperament-text-equal", vec![])
    }

    // Suits music of { $years }.
    pub fn temperament_text(years: Say) -> Say {
        Say::Message("temperament-text", vec![("years", years)])
    }

    // Modern, for music of any period.
    pub fn temperament_text_modern() -> Say {
        Say::Message("temperament-text-modern", vec![])
    }

    // In use: Equal.
    pub fn temperament_in_use_equal() -> Say {
        Say::Message("temperament-in-use-equal", vec![])
    }

    // In use: { $title }. Cents from equal, on top of the curve: { $notes }.
    pub fn temperament_in_use(title: Say, notes: Vec<Say>) -> Say {
        Say::Message("temperament-in-use", vec![("title", title), ("notes", Say::Series(notes))])
    }

    // { $note } { $cents }
    pub fn temperament_note(note: u8, cents: Number) -> Say {
        Say::Message("temperament-note", vec![("note", Say::Note(note)), ("cents", Say::Number(cents))])
    }

    // The graph is this piano's tuning curve. Pick another temperament to see which notes it moves.
    pub fn temperament_graph_equal() -> Say {
        Say::Message("temperament-graph-equal", vec![])
    }

    // The heavy line is this piano's tuning curve in { $title }, and the thin one is the same curve in Equal.
    pub fn temperament_graph(title: Say) -> Say {
        Say::Message("temperament-graph", vec![("title", title)])
    }

    // Off
    pub fn raise_off() -> Say {
        Say::Message("raise-off", vec![])
    }

    // Tune straight to the target. Fine for a piano within about 10 cents of pitch.
    pub fn raise_off_about() -> Say {
        Say::Message("raise-off.about", vec![])
    }

    // Six keys below
    pub fn raise_six_below() -> Say {
        Say::Message("raise-six-below", vec![])
    }

    // Averages how flat the six keys below were, and aims past by a share of that: about 12% in the bass, up to 38% in the treble.
    pub fn raise_six_below_about() -> Say {
        Say::Message("raise-six-below.about", vec![])
    }

    // Last seven keys
    pub fn raise_last_seven() -> Say {
        Say::Message("raise-last-seven", vec![])
    }

    // The same idea, but this key counts too and the nearest count most. It follows sooner where a piano is flat in patches.
    pub fn raise_last_seven_about() -> Say {
        Say::Message("raise-last-seven.about", vec![])
    }

    // Its own flatness
    pub fn raise_own() -> Say {
        Say::Message("raise-own", vec![])
    }

    // Goes by this key alone: 10% of how flat it was on wound strings, 30% on plain ones, 36% from { KEY("F5") } up. One bad reading goes straight into the target.
    pub fn raise_own_about() -> Say {
        Say::Message("raise-own.about", vec![])
    }

    // Every eighth key
    pub fn raise_every_eighth() -> Say {
        Say::Message("raise-every-eighth", vec![])
    }

    // One key's flatness serves for it and the next seven: a quarter of it, or a third just above the break. Coarse, as it misses how those keys differ.
    pub fn raise_every_eighth_about() -> Say {
        Say::Message("raise-every-eighth.about", vec![])
    }

    // Bridge model
    pub fn raise_bridge() -> Say {
        Say::Message("raise-bridge", vec![])
    }

    // Works out how far the strings still to come will press the bridge down, so it aims less far past. Calculated from typical pianos, not measured on yours.
    pub fn raise_bridge_about() -> Say {
        Say::Message("raise-bridge.about", vec![])
    }

    // { $title } (good default)
    pub fn raise_good_default(title: Say) -> Say {
        Say::Message("raise-good-default", vec![("title", title)])
    }

    // Not sure? Start here: it comes from a CyberTuner patent of 1998.
    //     { $detail }
    pub fn raise_start_here(detail: Say) -> Say {
        Say::Message("raise-start-here", vec![("detail", detail)])
    }

    // { $order ->
    //         [up] Tune: from { KEY("A0") } up to { KEY("C8") }, unisons as you go
    //         [tenor] Tune: from the tenor up to { KEY("C8") }, then the bass downward
    //        *[any] Tune: in any order
    //     }
    //     { $about }
    //     If all is 40 cents flat: { $low } cents past at { KEY("A1") }, { $middle } at { KEY("A4") }, { $high } at { KEY("A6") }.
    pub fn raise_detail(order: &'static str, about: Say, low: Number, middle: Number, high: Number) -> Say {
        Say::Message("raise-detail", vec![("order", Say::Word(one_of(order, &["up", "tenor", "any"]))), ("about", about), ("low", Say::Number(low)), ("middle", Say::Number(middle)), ("high", Say::Number(high))])
    }

    // The before pass is { $middle } in the middle. { $advice }
    pub fn raise_before(middle: Say, advice: Say) -> Say {
        Say::Message("raise-before", vec![("middle", middle), ("advice", advice)])
    }

    // Close to pitch. Tune straight to the target.
    pub fn raise_advice_close() -> Say {
        Say::Message("raise-advice-close", vec![])
    }

    // One pass, either straight to the target or with a small pitch raise.
    pub fn raise_advice_one() -> Say {
        Say::Message("raise-advice-one", vec![])
    }

    // One pass with the pitch raise on, then a fine pass.
    pub fn raise_advice_fine() -> Say {
        Say::Message("raise-advice-fine", vec![])
    }

    // One pass with the pitch raise on, then sweep again and fine tune.
    pub fn raise_advice_sweep() -> Say {
        Say::Message("raise-advice-sweep", vec![])
    }

    // More than 50 cents off. Make a rough pass first, then sweep again and tune. Old or rusty strings can break.
    pub fn raise_advice_rough() -> Say {
        Say::Message("raise-advice-rough", vec![])
    }

    // It needs a before pass of this visit to work from.
    pub fn raise_needs_sweep() -> Say {
        Say::Message("raise-needs-sweep", vec![])
    }

    // You tune straight to the target. Turn it on for a piano more than about 10 cents from pitch.
    pub fn raise_not_on() -> Say {
        Say::Message("raise-not-on", vec![])
    }

    // The thin line is the target and the heavy one is where to aim. The faint ones are the other ways to guess.
    pub fn raise_graph() -> Say {
        Say::Message("raise-graph", vec![])
    }

    // The thin line is the target and the heavy one is where to aim, on a piano 40 cents flat until this visit has a before pass.
    pub fn raise_graph_example() -> Say {
        Say::Message("raise-graph-example", vec![])
    }

    // The heavy line is the target. The faint ones are where each way to guess would aim.
    pub fn raise_graph_off() -> Say {
        Say::Message("raise-graph-off", vec![])
    }

    // The heavy line is the target. The faint ones are where each way to guess would aim on a piano 40 cents flat, until this visit has a before pass.
    pub fn raise_graph_off_example() -> Say {
        Say::Message("raise-graph-off-example", vec![])
    }

    // This pitch raise was made for the order "{ $order }". In another order its amounts are off.
    pub fn raise_other_order(order: Say) -> Say {
        Say::Message("raise-other-order", vec![("order", order)])
    }

    // My own order
    pub fn order_free() -> Say {
        Say::Message("order-free", vec![])
    }

    // No guide. Strike any key.
    pub fn order_free_about() -> Say {
        Say::Message("order-free.about", vec![])
    }

    // { KEY("A0") } up to { KEY("C8") }
    pub fn order_up() -> Say {
        Say::Message("order-up", vec![])
    }

    // Every key in turn, with its unisons. Most pitch raise methods expect this order.
    pub fn order_up_about() -> Say {
        Say::Message("order-up.about", vec![])
    }

    // Tenor up, then bass down
    pub fn order_tenor() -> Say {
        Say::Message("order-tenor", vec![])
    }

    // From the lowest plain string up to { KEY("C8") }, then from the top of the wound strings down to { KEY("A0") }.
    pub fn order_tenor_about() -> Say {
        Say::Message("order-tenor.about", vec![])
    }

    // Temperament in thirds
    pub fn order_thirds() -> Say {
        Say::Message("order-thirds", vec![])
    }

    // Splits the octaves between { KEY("A2") } and { KEY("A4") } into thirds, then fills in with fourths. Any error shows up at the last step, where you share it out.
    pub fn order_thirds_about() -> Say {
        Say::Message("order-thirds.about", vec![])
    }

    // Beat windows
    pub fn order_windows() -> Say {
        Say::Message("order-windows", vec![])
    }

    // Each new key must beat faster than one interval and slower than another, so every step is a yes or no.
    pub fn order_windows_about() -> Say {
        Say::Message("order-windows.about", vec![])
    }

    // Fourths and fifths
    pub fn order_circle() -> Say {
        Say::Message("order-circle", vec![])
    }

    // Goes around by fourths and fifths from { KEY("A3") } and ends where it began.
    pub fn order_circle_about() -> Say {
        Say::Message("order-circle.about", vec![])
    }

    // Step { $n } of { $of }, { $key }
    pub fn step_now(n: usize, of: usize, key: u8) -> Say {
        Say::Message("step-now", vec![("n", Say::Count(n)), ("of", Say::Count(of)), ("key", Say::Key(key))])
    }

    // Step { $n } of { $of }, { $key }: { $what }
    pub fn step_now_do(n: usize, of: usize, key: u8, what: Say) -> Say {
        Say::Message("step-now-do", vec![("n", Say::Count(n)), ("of", Say::Count(of)), ("key", Say::Key(key)), ("what", what)])
    }

    // { $n }. { $key }
    pub fn step_title(n: usize, key: u8) -> Say {
        Say::Message("step-title", vec![("n", Say::Count(n)), ("key", Say::Key(key))])
    }

    // { $a }; { $b }
    pub fn step_both(a: Say, b: Say) -> Say {
        Say::Message("step-both", vec![("a", a), ("b", b)])
    }

    // { $at ->
    //         [start] Set it to your fork, or to its target
    //        *[middle] set it to your fork, or to its target
    //     }
    pub fn step_fork(at: &'static str) -> Say {
        Say::Message("step-fork", vec![("at", Say::Word(one_of(at, &["start", "middle"])))])
    }

    // { $at ->
    //         [start]
    //             { $interval ->
    //                 [minor-third] Minor third
    //                 [third] Third
    //                 [fourth] Fourth
    //                 [fifth] Fifth
    //                 [sixth] Sixth
    //                *[octave] Octave
    //             }
    //        *[middle]
    //             { $interval ->
    //                 [minor-third] minor third
    //                 [third] third
    //                 [fourth] fourth
    //                 [fifth] fifth
    //                 [sixth] sixth
    //                *[octave] octave
    //             }
    //     } { $way ->
    //         [up] up
    //        *[down] down
    //     } from { $from }
    pub fn step_from(interval: &'static str, way: &'static str, from: u8, at: &'static str) -> Say {
        Say::Message("step-from", vec![("interval", Say::Word(one_of(interval, &["minor-third", "third", "fourth", "fifth", "sixth", "octave"]))), ("way", Say::Word(one_of(way, &["up", "down"]))), ("from", Say::Key(from)), ("at", Say::Word(one_of(at, &["start", "middle"])))])
    }

    // { $step }, a cent wide as a 4:2 octave
    pub fn step_wide_4_2(step: Say) -> Say {
        Say::Message("step-wide-4-2", vec![("step", step)])
    }

    // { $step }, a cent wide as a 6:3 octave
    pub fn step_wide_6_3(step: Say) -> Say {
        Say::Message("step-wide-6-3", vec![("step", step)])
    }

    // { $step }. Then check { $low }–{ $high }: a quarter of its error belongs to each of the last four fourths
    pub fn step_share_out(step: Say, low: u8, high: u8) -> Say {
        Say::Message("step-share-out", vec![("step", step), ("low", Say::Key(low)), ("high", Say::Key(high))])
    }

    // { $step }, with no beat
    pub fn step_no_beat(step: Say) -> Say {
        Say::Message("step-no-beat", vec![("step", step)])
    }

    // { $step }. The thirds speed up evenly from here
    pub fn step_even(step: Say) -> Say {
        Say::Message("step-even", vec![("step", step)])
    }

    // { $step }. Then check { $low }–{ $high }, where the circle closes
    pub fn step_circle(step: Say, low: u8, high: u8) -> Say {
        Say::Message("step-circle", vec![("step", step), ("low", Say::Key(low)), ("high", Say::Key(high))])
    }

    // { $lower } with { $upper } { $beats }
    pub fn step_check(lower: u8, upper: u8, beats: Say) -> Say {
        Say::Message("step-check", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper)), ("beats", beats)])
    }

    // { $lower } with { $upper } { $beats }, faster than { $slow-lower } with { $slow-upper } at { $slow-beats } and slower than { $fast-lower } with { $fast-upper } at { $fast-beats }
    pub fn step_check_between(lower: u8, upper: u8, beats: Say, slow_lower: u8, slow_upper: u8, slow_beats: Say, fast_lower: u8, fast_upper: u8, fast_beats: Say) -> Say {
        Say::Message("step-check-between", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper)), ("beats", beats), ("slow-lower", Say::Key(slow_lower)), ("slow-upper", Say::Key(slow_upper)), ("slow-beats", slow_beats), ("fast-lower", Say::Key(fast_lower)), ("fast-upper", Say::Key(fast_upper)), ("fast-beats", fast_beats)])
    }

    // { $family ->
    //         [equal] Equal temperament, or very close to it
    //         [mild] A mildly unequal temperament
    //         [strong] A strongly unequal temperament
    //        *[meantone] A meantone temperament
    //     }
    pub fn last_is(family: &'static str) -> Say {
        Say::Message("last-is", vec![("family", Say::Word(one_of(family, &["equal", "mild", "strong", "meantone"])))])
    }

    // { $family ->
    //         [equal] Probably equal temperament, or very close to it
    //         [mild] Probably a mildly unequal temperament
    //         [strong] Probably a strongly unequal temperament
    //        *[meantone] Probably a meantone temperament
    //     }
    pub fn last_is_probably(family: &'static str) -> Say {
        Say::Message("last-is-probably", vec![("family", Say::Word(one_of(family, &["equal", "mild", "strong", "meantone"])))])
    }

    // Can't tell which temperament
    pub fn last_unknown() -> Say {
        Say::Message("last-unknown", vec![])
    }

    // From { $keys } of the before pass on { $date }.
    pub fn last_from(keys: Say, date: f64) -> Say {
        Say::Message("last-from", vec![("keys", keys), ("date", Say::Date(date))])
    }

    // The keys have drifted too unevenly, about { $cents } cents each, for any pattern to be trusted.
    pub fn last_uneven(cents: Number) -> Say {
        Say::Message("last-uneven", vec![("cents", Say::Number(cents))])
    }

    // The keys have drifted about { $cents } cents each on their own, as much as the temperaments differ.
    pub fn last_drifted(cents: Number) -> Say {
        Say::Message("last-drifted", vec![("cents", Say::Number(cents))])
    }

    // The octaves were stretched, as a tuner or a tuning app does it.
    pub fn last_stretched() -> Say {
        Say::Message("last-stretched", vec![])
    }

    // The octaves weren't stretched, as with a plain chromatic tuner.
    pub fn last_not_stretched() -> Say {
        Say::Message("last-not-stretched", vec![])
    }

    // { $way ->
    //         [flat] The middle now sits { $cents } cents flat of A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
    //         [sharp] The middle now sits { $cents } cents sharp of A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
    //        *[level] The middle now sits at A440, so the last { KEY("A4") } was somewhere from { $low } to { $high } Hz.
    //     }
    pub fn last_pitch(cents: Number, way: &'static str, low: Number, high: Number) -> Say {
        Say::Message("last-pitch", vec![("cents", Say::Number(cents)), ("way", Say::Word(one_of(way, &["level", "flat", "sharp"]))), ("low", Say::Number(low)), ("high", Say::Number(high))])
    }

    // The room is probably wetter than it was then: the notes just above the bass strings went sharp of the rest.
    pub fn last_wetter() -> Say {
        Say::Message("last-wetter", vec![])
    }

    // The room is probably drier than it was then: the notes just above the bass strings went flat of the rest.
    pub fn last_drier() -> Say {
        Say::Message("last-drier", vec![])
    }

    // Out of line with their neighbours: { $keys }.
    pub fn last_out_of_line(keys: Vec<Say>) -> Say {
        Say::Message("last-out-of-line", vec![("keys", Say::List(keys))])
    }

    // { $count } more
    pub fn last_more(count: usize) -> Say {
        Say::Message("last-more", vec![("count", Say::Count(count))])
    }

    // { $family ->
    //         [equal] Equal, or nearly
    //         [mild] Mildly unequal
    //         [strong] Strongly unequal
    //        *[meantone] Meantone
    //     }
    pub fn last_family(family: &'static str) -> Say {
        Say::Message("last-family", vec![("family", Say::Word(one_of(family, &["equal", "mild", "strong", "meantone"])))])
    }

    // Nearest: { $first }, then { $second }
    pub fn last_nearest(first: Say, second: Say) -> Say {
        Say::Message("last-nearest", vec![("first", first), ("second", second)])
    }

    // None of these
    pub fn last_other() -> Say {
        Say::Message("last-other", vec![])
    }

    // { $cents } cents
    pub fn cents(cents: Number) -> Say {
        Say::Message("cents", vec![("cents", Say::Number(cents))])
    }

    // { $cents } cents
    pub fn cents_size(cents: Number) -> Say {
        Say::Message("cents-size", vec![("cents", Say::Number(cents))])
    }

    // { $cents } c
    pub fn cents_short(cents: Number) -> Say {
        Say::Message("cents-short", vec![("cents", Say::Number(cents))])
    }

    // ± { $cents } cents
    pub fn give_or_take(cents: Number) -> Say {
        Say::Message("give-or-take", vec![("cents", Say::Number(cents))])
    }

    // { $cents } cents apart
    pub fn strings_apart(cents: Number) -> Say {
        Say::Message("strings-apart", vec![("cents", Say::Number(cents))])
    }

    // { $rate }/s
    pub fn beats(rate: Number) -> Say {
        Say::Message("beats", vec![("rate", Say::Number(rate))])
    }

    // { $rate } a second
    pub fn beats_long(rate: Number) -> Say {
        Say::Message("beats-long", vec![("rate", Say::Number(rate))])
    }

    // no beat
    pub fn beats_none() -> Say {
        Say::Message("beats-none", vec![])
    }

    // { $seconds } s
    pub fn seconds(seconds: Number) -> Say {
        Say::Message("seconds", vec![("seconds", Say::Number(seconds))])
    }

    // { $minutes }:{ $seconds }
    pub fn clock(minutes: Number, seconds: Number) -> Say {
        Say::Message("clock", vec![("minutes", Say::Number(minutes)), ("seconds", Say::Number(seconds))])
    }

    // { $minutes } min { $seconds } s
    pub fn minutes_and_seconds(minutes: Number, seconds: Number) -> Say {
        Say::Message("minutes-and-seconds", vec![("minutes", Say::Number(minutes)), ("seconds", Say::Number(seconds))])
    }

    // { $n }%
    pub fn percent(n: Number) -> Say {
        Say::Message("percent", vec![("n", Say::Number(n))])
    }

    // { $n } of { $of }
    pub fn part_of(n: usize, of: usize) -> Say {
        Say::Message("part-of", vec![("n", Say::Count(n)), ("of", Say::Count(of))])
    }

    // { $from } to { $to }
    pub fn key_range(from: u8, to: u8) -> Say {
        Say::Message("key-range", vec![("from", Say::Key(from)), ("to", Say::Key(to))])
    }

    // { $from } to { $to }
    pub fn day_range(from: f64, to: f64) -> Say {
        Say::Message("day-range", vec![("from", Say::Day(from)), ("to", Say::Day(to))])
    }

    // { $key } { $cents }
    pub fn key_and_cents(key: u8, cents: Number) -> Say {
        Say::Message("key-and-cents", vec![("key", Say::Key(key)), ("cents", Say::Number(cents))])
    }

    // { $a }, { $b }
    pub fn two_facts(a: Say, b: Say) -> Say {
        Say::Message("two-facts", vec![("a", a), ("b", b)])
    }

    // { $a } { $b }
    pub fn two_sentences(a: Say, b: Say) -> Say {
        Say::Message("two-sentences", vec![("a", a), ("b", b)])
    }

    // { $count ->
    //         [one] { $count } strike
    //        *[other] { $count } strikes
    //     }
    pub fn strikes(count: usize) -> Say {
        Say::Message("strikes", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } key
    //        *[other] { $count } keys
    //     }
    pub fn keys(count: usize) -> Say {
        Say::Message("keys", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } partial
    //        *[other] { $count } partials
    //     }
    pub fn partials(count: usize) -> Say {
        Say::Message("partials", vec![("count", Say::Count(count))])
    }

    // { $count ->
    //         [one] { $count } string
    //        *[other] { $count } strings
    //     }
    pub fn strings(count: usize) -> Say {
        Say::Message("strings", vec![("count", Say::Count(count))])
    }

    // { $way ->
    //         [flat] { $cents } cents flat
    //         [sharp] { $cents } cents sharp
    //        *[level] on pitch
    //     }
    pub fn flat_or_sharp(cents: Number, way: &'static str) -> Say {
        Say::Message("flat-or-sharp", vec![("cents", Say::Number(cents)), ("way", Say::Word(one_of(way, &["level", "flat", "sharp"])))])
    }

    // { $size } MB
    pub fn megabytes(size: Number) -> Say {
        Say::Message("megabytes", vec![("size", Say::Number(size))])
    }

    // under 1 MB
    pub fn megabytes_few() -> Say {
        Say::Message("megabytes-few", vec![])
    }

    // Practice piano
    pub fn piano_practice() -> Say {
        Say::Message("piano-practice", vec![])
    }

    // Piano { $n }
    pub fn piano_numbered(n: usize) -> Say {
        Say::Message("piano-numbered", vec![("n", Say::Count(n))])
    }

    // Visit { $n }, { $day }
    pub fn piano_visit(n: usize, day: f64) -> Say {
        Say::Message("piano-visit", vec![("n", Say::Count(n)), ("day", Say::Day(day))])
    }

    // { $visits }, { $strikes }
    pub fn piano_summary(visits: Say, strikes: Say) -> Say {
        Say::Message("piano-summary", vec![("visits", visits), ("strikes", strikes)])
    }

    // { $visits }, { $strikes }, curve locked
    pub fn piano_summary_locked(visits: Say, strikes: Say) -> Say {
        Say::Message("piano-summary-locked", vec![("visits", visits), ("strikes", strikes)])
    }

    // { $count ->
    //         [one] { $count } visit
    //        *[other] { $count } visits
    //     }
    pub fn visits(count: usize) -> Say {
        Say::Message("visits", vec![("count", Say::Count(count))])
    }

    // { $client }'s piano
    pub fn piano_of_client(client: &str) -> Say {
        Say::Message("piano-of-client", vec![("client", Say::Text(client.to_owned()))])
    }

    // Find it
    pub fn piano_plain_low_auto() -> Say {
        Say::Message("piano-plain-low-auto", vec![])
    }

    // Not sure
    pub fn piano_plain_low_unknown() -> Say {
        Say::Message("piano-plain-low-unknown", vec![])
    }

    // Visit { $n } began on { $day } and has { $strikes }.
    pub fn piano_visit_info(n: usize, day: f64, strikes: Say) -> Say {
        Say::Message("piano-visit-info", vec![("n", Say::Count(n)), ("day", Say::Day(day)), ("strikes", strikes)])
    }

    // Curve locked on { $day } from { $keys }.
    pub fn piano_locked(day: f64, keys: Say) -> Say {
        Say::Message("piano-locked", vec![("day", Say::Day(day)), ("keys", keys)])
    }

    // No keys measured yet, so targets are those of a typical piano.
    pub fn piano_not_measured() -> Say {
        Say::Message("piano-not-measured", vec![])
    }

    // { $keys } measured. Lock the curve on Sweep to tune to it.
    pub fn piano_measured_unlocked(keys: Say) -> Say {
        Say::Message("piano-measured-unlocked", vec![("keys", keys)])
    }

    // { $keys } measured.
    pub fn piano_measured(keys: Say) -> Say {
        Say::Message("piano-measured", vec![("keys", keys)])
    }

    // The lowest plain string is { $key }.
    pub fn piano_lowest_plain(key: u8) -> Say {
        Say::Message("piano-lowest-plain", vec![("key", Say::Key(key))])
    }

    // This may not be { $piano }. Its saved strings don't match these.
    pub fn wrong_piano(piano: &str) -> Say {
        Say::Message("wrong-piano", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // This may not be { $piano }. Its saved strings don't match these, but those of { $other } do.
    pub fn wrong_piano_fits(piano: &str, other: &str) -> Say {
        Say::Message("wrong-piano-fits", vec![("piano", Say::Text(piano.to_owned())), ("other", Say::Text(other.to_owned()))])
    }

    // Some strikes saved under { $piano }, from { $days }, may be another piano's.
    pub fn wrong_piano_mixed(piano: &str, days: Vec<Say>) -> Say {
        Say::Message("wrong-piano-mixed", vec![("piano", Say::Text(piano.to_owned())), ("days", Say::List(days))])
    }

    // Too many of these strings differ from the ones saved for { $piano }. Pitch isn't counted, so drift or a pitch raise doesn't cause this. New strings can.
    pub fn move_why_other(piano: &str) -> Say {
        Say::Message("move-why-other", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // The strikes just made match some of those saved for { $piano }, but not the ones ticked here.
    pub fn move_why_mixed(piano: &str) -> Say {
        Say::Message("move-why-mixed", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // Readings and sound move together, and nothing is lost: they can be moved back the same way.
    pub fn move_why() -> Say {
        Say::Message("move-why", vec![])
    }

    // { $strikes } moved to { $piano }.
    pub fn moved(strikes: Say, piano: &str) -> Say {
        Say::Message("moved", vec![("strikes", strikes), ("piano", Say::Text(piano.to_owned()))])
    }

    // That piano is open now.
    pub fn moved_open() -> Say {
        Say::Message("moved-open", vec![])
    }

    // { $piano }'s curve was locked with them in it: unlock it on Sweep and lock it again.
    pub fn moved_locked(piano: &str) -> Say {
        Say::Message("moved-locked", vec![("piano", Say::Text(piano.to_owned()))])
    }

    // { $days }, { $strikes }
    pub fn move_group(days: Say, strikes: Say) -> Say {
        Say::Message("move-group", vec![("days", days), ("strikes", strikes)])
    }

    // Latest
    pub fn move_latest() -> Say {
        Say::Message("move-latest", vec![])
    }

    // A new piano
    pub fn move_new() -> Say {
        Say::Message("move-new", vec![])
    }

    // { $pianos } and { $strikes }, { $size }
    pub fn settings_storage(pianos: Say, strikes: Say, size: Say) -> Say {
        Say::Message("settings-storage", vec![("pianos", pianos), ("strikes", strikes), ("size", size)])
    }

    // { $pitch } Hz, { $curve }
    pub fn settings_new_pianos_now(pitch: Number, curve: Say) -> Say {
        Say::Message("settings-new-pianos-now", vec![("pitch", Say::Number(pitch)), ("curve", curve)])
    }

    // { $count ->
    //         [one] { $count } piano
    //        *[other] { $count } pianos
    //     }
    pub fn pianos(count: usize) -> Say {
        Say::Message("pianos", vec![("count", Say::Count(count))])
    }

    // The screens this version came with.
    pub fn settings_screens_own() -> Say {
        Say::Message("settings-screens-own", vec![])
    }

    // Newer screens, from { $day }.
    pub fn settings_screens_newer(day: f64) -> Say {
        Say::Message("settings-screens-newer", vec![("day", Say::Date(day))])
    }

    // New
    pub fn news_new() -> Say {
        Say::Message("news-new", vec![])
    }

    // Version { $version }
    pub fn news_version(version: &str) -> Say {
        Say::Message("news-version", vec![("version", Say::Text(version.to_owned()))])
    }

    // { $n ->
    //         [one] { $day }, { $n } change
    //        *[other] { $day }, { $n } changes
    //     }
    pub fn news_about(day: f64, n: usize) -> Say {
        Say::Message("news-about", vec![("day", Say::Day(day)), ("n", Say::Count(n))])
    }

    // Fixed
    pub fn news_fixed() -> Say {
        Say::Message("news-fixed", vec![])
    }

    // Faster
    pub fn news_faster() -> Say {
        Say::Message("news-faster", vec![])
    }

    // Taken back
    pub fn news_taken_back() -> Say {
        Say::Message("news-taken-back", vec![])
    }

    // Stop
    pub fn app_stop() -> Say {
        Say::Message("app-stop", vec![])
    }

    // Listen
    pub fn app_listen() -> Say {
        Say::Message("app-listen", vec![])
    }

    // The microphone is off for this app. Turn it on in the device's settings.
    pub fn app_no_mic() -> Say {
        Say::Message("app-no-mic", vec![])
    }

    // Every key once
    pub fn recording_sweep() -> Say {
        Say::Message("recording-sweep", vec![])
    }

    // The most useful part, best before a tuning.
    pub fn recording_sweep_about() -> Say {
        Say::Message("recording-sweep.about", vec![])
    }

    // The room
    pub fn recording_room() -> Say {
        Say::Message("recording-room", vec![])
    }

    // What the room sounds like with nothing playing.
    pub fn recording_room_about() -> Say {
        Say::Message("recording-room.about", vec![])
    }

    // Bottom and top, soft and loud
    pub fn recording_ends() -> Say {
        Say::Message("recording-ends", vec![])
    }

    // The keys that are hardest to hear.
    pub fn recording_ends_about() -> Say {
        Say::Message("recording-ends.about", vec![])
    }

    // Octaves together
    pub fn recording_octaves() -> Say {
        Say::Message("recording-octaves", vec![])
    }

    // Two keys at once, up the keyboard.
    pub fn recording_octaves_about() -> Say {
        Say::Message("recording-octaves.about", vec![])
    }

    // Hold, then let go
    pub fn recording_release() -> Say {
        Say::Message("recording-release", vec![])
    }

    // What the dampers do to the reading.
    pub fn recording_release_about() -> Say {
        Say::Message("recording-release.about", vec![])
    }

    // Room sounds over a note
    pub fn recording_noise() -> Say {
        Say::Message("recording-noise", vec![])
    }

    // Talking, clapping and knocking while a key rings.
    pub fn recording_noise_about() -> Say {
        Say::Message("recording-noise.about", vec![])
    }

    // Check intervals
    pub fn recording_checks() -> Say {
        Say::Message("recording-checks", vec![])
    }

    // Real beats, to time against the expected ones.
    pub fn recording_checks_about() -> Say {
        Say::Message("recording-checks.about", vec![])
    }

    // One string, then all
    pub fn recording_unisons() -> Say {
        Say::Message("recording-unisons", vec![])
    }

    // Needs a mute strip.
    pub fn recording_unisons_about() -> Say {
        Say::Message("recording-unisons.about", vec![])
    }

    // Turning a pin
    pub fn recording_pins() -> Say {
        Say::Message("recording-pins", vec![])
    }

    // While you tune, on four keys.
    pub fn recording_pins_about() -> Say {
        Say::Message("recording-pins.about", vec![])
    }

    // { $count ->
    //         [one] { $count } second. { $about }
    //        *[other] { $count } seconds. { $about }
    //     }
    pub fn recording_part_seconds(count: usize, about: Say) -> Say {
        Say::Message("recording-part-seconds", vec![("count", Say::Count(count)), ("about", about)])
    }

    // { $count ->
    //         [one] { $count } minute. { $about }
    //        *[other] { $count } minutes. { $about }
    //     }
    pub fn recording_part_minutes(count: usize, about: Say) -> Say {
        Say::Message("recording-part-minutes", vec![("count", Say::Count(count)), ("about", about)])
    }

    // Done
    pub fn recording_part_done() -> Say {
        Say::Message("recording-part-done", vec![])
    }

    // { $part }: all recorded.
    pub fn recording_all(part: Say) -> Say {
        Say::Message("recording-all", vec![("part", part)])
    }

    // Quiet
    pub fn recording_quiet() -> Say {
        Say::Message("recording-quiet", vec![])
    }

    // Talk
    pub fn recording_talk() -> Say {
        Say::Message("recording-talk", vec![])
    }

    // Keep the room quiet and don't touch the piano.
    pub fn recording_do_quiet() -> Say {
        Say::Message("recording-do-quiet", vec![])
    }

    // Talk in a normal voice, without playing.
    pub fn recording_do_talk() -> Say {
        Say::Message("recording-do-talk", vec![])
    }

    // Mute all strings of { $key } but one, tap Ready, then play it once and let it ring.
    pub fn recording_do_one_string(key: u8) -> Say {
        Say::Message("recording-do-one-string", vec![("key", Say::Key(key))])
    }

    // Take the mute out, tap Ready, then play { $key } once and let it ring.
    pub fn recording_do_all_strings(key: u8) -> Say {
        Say::Message("recording-do-all-strings", vec![("key", Say::Key(key))])
    }

    // { $how ->
    //         [softly] Play it once, softly, and let it ring.
    //         [loudly] Play it once, loudly, and let it ring.
    //        *[medium] Play it once, at a medium level, and let it ring.
    //     }
    pub fn recording_do_strike(how: &'static str) -> Say {
        Say::Message("recording-do-strike", vec![("how", Say::Word(one_of(how, &["medium", "softly", "loudly"])))])
    }

    // { $interval ->
    //         [octave] Play both together, an octave, and hold them for 2 seconds.
    //         [third] Play both together, a major third, and hold them for 2 seconds.
    //         [fourth] Play both together, a fourth, and hold them for 2 seconds.
    //         [fifth] Play both together, a fifth, and hold them for 2 seconds.
    //         [sixth] Play both together, a major sixth, and hold them for 2 seconds.
    //         [tenth] Play both together, a major tenth, and hold them for 2 seconds.
    //        *[seventeenth] Play both together, a major seventeenth, and hold them for 2 seconds.
    //     }
    pub fn recording_do_pair(interval: &'static str) -> Say {
        Say::Message("recording-do-pair", vec![("interval", Say::Word(one_of(interval, &["octave", "third", "fourth", "fifth", "sixth", "tenth", "seventeenth"])))])
    }

    // Play it and keep the key down until it says to let go.
    pub fn recording_do_release() -> Say {
        Say::Message("recording-do-release", vec![])
    }

    // Keep holding.
    pub fn recording_do_hold() -> Say {
        Say::Message("recording-do-hold", vec![])
    }

    // Let go now.
    pub fn recording_do_let_go() -> Say {
        Say::Message("recording-do-let-go", vec![])
    }

    // { $noise ->
    //         [talk] Play it, and as soon as it sounds, talk in a normal voice.
    //         [clap] Play it, and as soon as it sounds, clap your hands twice.
    //         [knock] Play it, and as soon as it sounds, knock on the case.
    //        *[rustle] Play it, and as soon as it sounds, rustle paper or jingle keys.
    //     }
    pub fn recording_do_noise(noise: &'static str) -> Say {
        Say::Message("recording-do-noise", vec![("noise", Say::Word(one_of(noise, &["talk", "clap", "knock", "rustle"])))])
    }

    // { $noise ->
    //         [talk] Now talk in a normal voice while it rings.
    //         [clap] Now clap your hands twice while it rings.
    //         [knock] Now knock on the case while it rings.
    //        *[rustle] Now rustle paper or jingle keys while it rings.
    //     }
    pub fn recording_do_noise_now(noise: &'static str) -> Say {
        Say::Message("recording-do-noise-now", vec![("noise", Say::Word(one_of(noise, &["talk", "clap", "knock", "rustle"])))])
    }

    // Put the lever on a pin of { $key } and tap Ready. Then strike and turn as you normally tune.
    pub fn recording_do_pin_ready(key: u8) -> Say {
        Say::Message("recording-do-pin-ready", vec![("key", Say::Key(key))])
    }

    // Strike and turn as you normally do. Tap Done when it's in tune.
    pub fn recording_do_pin() -> Say {
        Say::Message("recording-do-pin", vec![])
    }

    // Tap Listen first.
    pub fn recording_listen() -> Say {
        Say::Message("recording-listen", vec![])
    }

    // The dampers weren't heard. Hold the key until it says to let go.
    pub fn recording_no_dampers() -> Say {
        Say::Message("recording-no-dampers", vec![])
    }

    // Too loud for the microphone. Play it softer, or move further away.
    pub fn recording_too_loud() -> Say {
        Say::Message("recording-too-loud", vec![])
    }

    // Too quiet to measure. Play it firmer, or move closer.
    pub fn recording_too_quiet() -> Say {
        Say::Message("recording-too-quiet", vec![])
    }

    // { $keys } didn't read clearly. Play it again and let it ring.
    pub fn recording_not_clear(keys: Vec<Say>) -> Say {
        Say::Message("recording-not-clear", vec![("keys", Say::List(keys))])
    }

    // That sounded like { $heard }. Play { $keys }.
    pub fn recording_other_key(heard: u8, keys: Vec<Say>) -> Say {
        Say::Message("recording-other-key", vec![("heard", Say::Key(heard)), ("keys", Say::List(keys))])
    }

    // Got { $keys }.
    pub fn recording_got(keys: Vec<Say>) -> Say {
        Say::Message("recording-got", vec![("keys", Say::List(keys))])
    }

    // Got { $keys }, marked as not sure.
    pub fn recording_got_unsure(keys: Vec<Say>) -> Say {
        Say::Message("recording-got-unsure", vec![("keys", Say::List(keys))])
    }

    // No session yet
    pub fn recording_no_session() -> Say {
        Say::Message("recording-no-session", vec![])
    }

    // Session { $day }, { $n } of { $of } parts done
    pub fn recording_session(day: f64, n: usize, of: usize) -> Say {
        Say::Message("recording-session", vec![("day", Say::Day(day)), ("n", Say::Count(n)), ("of", Say::Count(of))])
    }

    // Starting a part starts a session. Each part is saved as you go, so you can stop and come back.
    pub fn recording_start() -> Say {
        Say::Message("recording-start", vec![])
    }

    // { $count ->
    //         [one] { $count } take
    //        *[other] { $count } takes
    //     }
    pub fn takes(count: usize) -> Say {
        Say::Message("takes", vec![("count", Say::Count(count))])
    }

    // { $part }, { $n } of { $of }, about { $seconds } s left
    pub fn recording_left_seconds(part: Say, n: usize, of: usize, seconds: Number) -> Say {
        Say::Message("recording-left-seconds", vec![("part", part), ("n", Say::Count(n)), ("of", Say::Count(of)), ("seconds", Say::Number(seconds))])
    }

    // { $part }, { $n } of { $of }, about { $minutes } min left
    pub fn recording_left_minutes(part: Say, n: usize, of: usize, minutes: Number) -> Say {
        Say::Message("recording-left-minutes", vec![("part", part), ("n", Say::Count(n)), ("of", Say::Count(of)), ("minutes", Say::Number(minutes))])
    }

    // { $seconds } s
    pub fn recording_countdown(seconds: Number) -> Say {
        Say::Message("recording-countdown", vec![("seconds", Say::Number(seconds))])
    }

    // Strike each key once from { KEY("A0") } up, firmly, and let it ring about 2 seconds.
    pub fn sweep_first() -> Say {
        Say::Message("sweep-first", vec![])
    }

    // Strike each key once more from { KEY("A0") } up, now that it is tuned.
    pub fn sweep_first_after() -> Say {
        Say::Message("sweep-first-after", vec![])
    }

    // Go on with { $key }.
    pub fn sweep_go_on(key: u8) -> Say {
        Say::Message("sweep-go-on", vec![("key", Say::Key(key))])
    }

    // This pass is done.
    pub fn sweep_pass_done() -> Say {
        Say::Message("sweep-pass-done", vec![])
    }

    // Strike { $key }.
    pub fn sweep_strike(key: u8) -> Say {
        Say::Message("sweep-strike", vec![("key", Say::Key(key))])
    }

    // { $key } skipped.
    pub fn sweep_skipped(key: u8) -> Say {
        Say::Message("sweep-skipped", vec![("key", Say::Key(key))])
    }

    // Weak and skipped keys once more, from { $key }.
    pub fn sweep_redo(key: u8) -> Say {
        Say::Message("sweep-redo", vec![("key", Say::Key(key))])
    }

    // { $said } Next { $key }.
    pub fn sweep_next(said: Say, key: u8) -> Say {
        Say::Message("sweep-next", vec![("said", said), ("key", Say::Key(key))])
    }

    // Done in { $time }: { $keys }. Lock the curve, then tune.
    pub fn sweep_done(time: Say, keys: Vec<Say>) -> Say {
        Say::Message("sweep-done", vec![("time", time), ("keys", Say::List(keys))])
    }

    // Done in { $time }: { $keys }. The Client screen shows what changed.
    pub fn sweep_done_after(time: Say, keys: Vec<Say>) -> Say {
        Say::Message("sweep-done-after", vec![("time", time), ("keys", Say::List(keys))])
    }

    // { $count } good
    pub fn sweep_count_good(count: usize) -> Say {
        Say::Message("sweep-count-good", vec![("count", Say::Count(count))])
    }

    // { $count } weak
    pub fn sweep_count_weak(count: usize) -> Say {
        Say::Message("sweep-count-weak", vec![("count", Say::Count(count))])
    }

    // { $count } pitch only
    pub fn sweep_count_pitch_only(count: usize) -> Say {
        Say::Message("sweep-count-pitch-only", vec![("count", Say::Count(count))])
    }

    // { $count } skipped
    pub fn sweep_count_skipped(count: usize) -> Say {
        Say::Message("sweep-count-skipped", vec![("count", Say::Count(count))])
    }

    // No clear strike there. Strike { $key }.
    pub fn sweep_no_strike(key: u8) -> Say {
        Say::Message("sweep-no-strike", vec![("key", Say::Key(key))])
    }

    // waiting for { $key }
    pub fn sweep_waiting_for(key: u8) -> Say {
        Say::Message("sweep-waiting-for", vec![("key", Say::Key(key))])
    }

    // That sounded like { $heard }, not { $wanted }. Strike { $wanted }, or tap { $heard } on the keyboard to go there.
    pub fn sweep_other_key(heard: u8, wanted: u8) -> Say {
        Say::Message("sweep-other-key", vec![("heard", Say::Key(heard)), ("wanted", Say::Key(wanted))])
    }

    // That wasn't clear. Strike { $key } again.
    pub fn sweep_not_clear(key: u8) -> Say {
        Say::Message("sweep-not-clear", vec![("key", Say::Key(key))])
    }

    // Not { $key }
    pub fn sweep_not(key: u8) -> Say {
        Say::Message("sweep-not", vec![("key", Say::Key(key))])
    }

    // heard { $key }, sure { $sure }
    pub fn sweep_heard(key: u8, sure: Number) -> Say {
        Say::Message("sweep-heard", vec![("key", Say::Key(key)), ("sure", Say::Number(sure))])
    }

    // { $key } is still loose after { $count } strikes, so it is marked weak.
    pub fn sweep_weak(key: u8, count: usize) -> Say {
        Say::Message("sweep-weak", vec![("key", Say::Key(key)), ("count", Say::Count(count))])
    }

    // { $key } read, but it has too few partials to measure its stiffness.
    pub fn sweep_pitch_only(key: u8) -> Say {
        Say::Message("sweep-pitch-only", vec![("key", Say::Key(key))])
    }

    // { $key } read.
    pub fn sweep_read(key: u8) -> Say {
        Say::Message("sweep-read", vec![("key", Say::Key(key))])
    }

    // Strike { $key } again: too few partials came through.
    pub fn sweep_again_partials(key: u8) -> Say {
        Say::Message("sweep-again-partials", vec![("key", Say::Key(key))])
    }

    // Strike { $key } again: its strikes don't agree well enough yet.
    pub fn sweep_again_loose(key: u8) -> Say {
        Say::Message("sweep-again-loose", vec![("key", Say::Key(key))])
    }

    // Curve locked on { $keys }. Targets on Tune come from it now.
    pub fn sweep_locked(keys: Say) -> Say {
        Say::Message("sweep-locked", vec![("keys", keys)])
    }

    // Curve unlocked. Targets follow the strikes so far.
    pub fn sweep_unlocked() -> Say {
        Say::Message("sweep-unlocked", vec![])
    }

    // Let it ring
    pub fn sweep_state_ring() -> Say {
        Say::Message("sweep-state-ring", vec![])
    }

    // Once more
    pub fn sweep_state_again() -> Say {
        Say::Message("sweep-state-again", vec![])
    }

    // All read
    pub fn sweep_state_all() -> Say {
        Say::Message("sweep-state-all", vec![])
    }

    // Tap Listen, then strike it
    pub fn sweep_state_listen() -> Say {
        Say::Message("sweep-state-listen", vec![])
    }

    // Waiting for a strike
    pub fn sweep_state_waiting() -> Say {
        Say::Message("sweep-state-waiting", vec![])
    }

    // { $cents } ± { $give } cents
    pub fn sweep_stiffness(cents: Number, give: Number) -> Say {
        Say::Message("sweep-stiffness", vec![("cents", Say::Number(cents)), ("give", Say::Number(give))])
    }

    // { $quality ->
    //         [good] { $key }, good
    //         [weak] { $key }, weak
    //         [pitch-only] { $key }, pitch only
    //        *[again] { $key }, again
    //     }
    pub fn sweep_fit(key: u8, quality: &'static str) -> Say {
        Say::Message("sweep-fit", vec![("key", Say::Key(key)), ("quality", Say::Word(one_of(quality, &["good", "weak", "pitch-only", "again"])))])
    }

    // Nothing measured yet
    pub fn sweep_measured_none() -> Say {
        Say::Message("sweep-measured-none", vec![])
    }

    // { $strings } measured
    pub fn sweep_measured(strings: Say) -> Say {
        Say::Message("sweep-measured", vec![("strings", strings)])
    }

    // Locked { $date }
    pub fn sweep_curve_locked(date: f64) -> Say {
        Say::Message("sweep-curve-locked", vec![("date", Say::Date(date))])
    }

    // Settled
    pub fn sweep_curve_settled() -> Say {
        Say::Message("sweep-curve-settled", vec![])
    }

    // Settling, last change { $cents } cents
    pub fn sweep_curve_settling_by(cents: Number) -> Say {
        Say::Message("sweep-curve-settling-by", vec![("cents", Say::Number(cents))])
    }

    // Settling
    pub fn sweep_curve_settling() -> Say {
        Say::Message("sweep-curve-settling", vec![])
    }

    // A typical piano until keys are read
    pub fn sweep_curve_typical() -> Say {
        Say::Message("sweep-curve-typical", vec![])
    }

    // Locked on { $keys }
    pub fn sweep_lock_state(keys: Say) -> Say {
        Say::Message("sweep-lock-state", vec![("keys", keys)])
    }

    // Not locked
    pub fn sweep_lock_state_none() -> Say {
        Say::Message("sweep-lock-state-none", vec![])
    }

    // No two pianos have the same strings. The app measures yours first and works out from them where each key belongs. That takes about four minutes.
    pub fn tune_sweep_why() -> Say {
        Say::Message("tune-sweep-why", vec![])
    }

    // { $keys } measured so far. Go on until the curve has settled, then lock it, and the targets here come from it.
    pub fn tune_sweep_why_some(keys: Say) -> Say {
        Say::Message("tune-sweep-why-some", vec![("keys", keys)])
    }

    // Start the sweep
    pub fn tune_sweep_start() -> Say {
        Say::Message("tune-sweep-start", vec![])
    }

    // Go on with the sweep
    pub fn tune_sweep_go_on() -> Say {
        Say::Message("tune-sweep-go-on", vec![])
    }

    // Ready
    pub fn tune_ready() -> Say {
        Say::Message("tune-ready", vec![])
    }

    // tap Listen to start
    pub fn tune_ready_why() -> Say {
        Say::Message("tune-ready-why", vec![])
    }

    // tap Listen, or try the test piano
    pub fn tune_ready_why_test() -> Say {
        Say::Message("tune-ready-why-test", vec![])
    }

    // Listening
    pub fn tune_listening() -> Say {
        Say::Message("tune-listening", vec![])
    }

    // strike a key and let it ring
    pub fn tune_listening_why() -> Say {
        Say::Message("tune-listening-why", vec![])
    }

    // Listening for { $key }
    pub fn tune_listening_for(key: u8) -> Say {
        Say::Message("tune-listening-for", vec![("key", Say::Key(key))])
    }

    // every strike is read as this key
    pub fn tune_listening_for_why() -> Say {
        Say::Message("tune-listening-for-why", vec![])
    }

    // Measuring
    pub fn tune_measuring() -> Say {
        Say::Message("tune-measuring", vec![])
    }

    // let it ring
    pub fn tune_measuring_ring() -> Say {
        Say::Message("tune-measuring-ring", vec![])
    }

    // listening to the rest of the ring
    pub fn tune_measuring_rest() -> Say {
        Say::Message("tune-measuring-rest", vec![])
    }

    // could be { $key }, waiting for the whole ring
    pub fn tune_measuring_unsure(key: u8) -> Say {
        Say::Message("tune-measuring-unsure", vec![("key", Say::Key(key))])
    }

    // Strike again
    pub fn tune_again() -> Say {
        Say::Message("tune-again", vec![])
    }

    // Ignored
    pub fn tune_ignored() -> Say {
        Say::Message("tune-ignored", vec![])
    }

    // Settled
    pub fn tune_settled() -> Say {
        Say::Message("tune-settled", vec![])
    }

    // first look, sure { $sure }, { $give }
    pub fn tune_settled_first(sure: Number, give: Say) -> Say {
        Say::Message("tune-settled-first", vec![("sure", Say::Number(sure)), ("give", give)])
    }

    // first look, sure { $sure }
    pub fn tune_settled_first_only(sure: Number) -> Say {
        Say::Message("tune-settled-first-only", vec![("sure", Say::Number(sure))])
    }

    // full ring { $ring }, sure { $sure }, { $give }
    pub fn tune_settled_full(ring: Say, sure: Number, give: Say) -> Say {
        Say::Message("tune-settled-full", vec![("ring", ring), ("sure", Say::Number(sure)), ("give", give)])
    }

    // full ring { $ring }, sure { $sure }
    pub fn tune_settled_full_only(ring: Say, sure: Number) -> Say {
        Say::Message("tune-settled-full-only", vec![("ring", ring), ("sure", Say::Number(sure))])
    }

    // Strings apart
    pub fn tune_strings_apart() -> Say {
        Say::Message("tune-strings-apart", vec![])
    }

    // by { $cents } cents, tune the unison first
    pub fn tune_strings_apart_why(cents: Number) -> Say {
        Say::Message("tune-strings-apart-why", vec![("cents", Say::Number(cents))])
    }

    // Following { $key }
    pub fn tune_following(key: u8) -> Say {
        Say::Message("tune-following", vec![("key", Say::Key(key))])
    }

    // the number moves with the pin
    pub fn tune_following_live() -> Say {
        Say::Message("tune-following-live", vec![])
    }

    // strike it, or turn the pin while it rings
    pub fn tune_following_wait() -> Say {
        Say::Message("tune-following-wait", vec![])
    }

    // last strike { $cents } { $give }, read in { $seconds } s
    pub fn tune_following_strike(cents: Number, give: Say, seconds: Number) -> Say {
        Say::Message("tune-following-strike", vec![("cents", Say::Number(cents)), ("give", give), ("seconds", Say::Number(seconds))])
    }

    // { $key } took { $times }× as long as most last time
    pub fn slow_times(key: u8, times: Number) -> Say {
        Say::Message("slow-times", vec![("key", Say::Key(key)), ("times", Say::Number(times))])
    }

    // { $times ->
    //         [one] went back to { $key } once last time
    //        *[other] went back to { $key } { $times } times last time
    //     }
    pub fn slow_goes(key: u8, times: usize) -> Say {
        Say::Message("slow-goes", vec![("key", Say::Key(key)), ("times", Say::Count(times))])
    }

    // { $key } was left { $off } last time
    pub fn slow_left(key: u8, off: Say) -> Say {
        Say::Message("slow-left", vec![("key", Say::Key(key)), ("off", off)])
    }

    // Check with { $key }
    pub fn tune_check_with(key: u8) -> Say {
        Say::Message("tune-check-with", vec![("key", Say::Key(key))])
    }

    // Checking
    pub fn tune_checking() -> Say {
        Say::Message("tune-checking", vec![])
    }

    // { $lower } with { $upper }, let them ring
    pub fn tune_checking_why(lower: u8, upper: u8) -> Say {
        Say::Message("tune-checking-why", vec![("lower", Say::Key(lower)), ("upper", Say::Key(upper))])
    }

    // { $verdict ->
    //         [right] Right with { $key }
    //         [fast] Fast with { $key }
    //         [slow] Slow with { $key }
    //         [none] No beat with { $key }
    //        *[short] Too short
    //     }
    pub fn tune_checked(key: u8, verdict: &'static str) -> Say {
        Say::Message("tune-checked", vec![("key", Say::Key(key)), ("verdict", Say::Word(one_of(verdict, &["right", "fast", "slow", "none", "short"])))])
    }

    // { interval-inside } beats { $heard }, { $expected } expected
    pub fn tune_checked_why(interval: &'static str, heard: Say, expected: Say) -> Say {
        Say::Message("tune-checked-why", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"]))), ("heard", heard), ("expected", expected)])
    }

    // the { interval-inside } hardly beats, and hardly any beat was expected
    pub fn tune_checked_slow(interval: &'static str) -> Say {
        Say::Message("tune-checked-slow", vec![("interval", Say::Word(one_of(interval, &["third", "sixth", "tenth", "seventeenth", "fourth", "fifth"])))])
    }

    // strike both again, equally loud, and let them ring
    pub fn tune_checked_again() -> Say {
        Say::Message("tune-checked-again", vec![])
    }

    // Probably { $key }, { $sure }% sure. Strike it again.
    pub fn tune_probably(key: u8, sure: Number) -> Say {
        Say::Message("tune-probably", vec![("key", Say::Key(key)), ("sure", Say::Number(sure))])
    }

    // The pitch moved { $cents } cents since the last strike. Strike { $key } again.
    pub fn tune_pitch_moved(cents: Number, key: u8) -> Say {
        Say::Message("tune-pitch-moved", vec![("cents", Say::Number(cents)), ("key", Say::Key(key))])
    }

    // it doesn't sound like a string
    pub fn refused_no_partials() -> Say {
        Say::Message("refused-no-partials", vec![])
    }

    // the note began after this sound
    pub fn refused_started_later() -> Say {
        Say::Message("refused-started-later", vec![])
    }

    // the note was already ringing
    pub fn refused_ringing() -> Say {
        Say::Message("refused-ringing", vec![])
    }

    // it began too softly for a strike
    pub fn refused_no_attack() -> Say {
        Say::Message("refused-no-attack", vec![])
    }

    // too little of a piano in it
    pub fn refused_few_partials() -> Say {
        Say::Message("refused-few-partials", vec![])
    }

    // it was cut short
    pub fn refused_too_short() -> Say {
        Say::Message("refused-too-short", vec![])
    }

    // it died away too fast for a piano
    pub fn refused_dies_fast() -> Say {
        Say::Message("refused-dies-fast", vec![])
    }

    // it holds instead of fading
    pub fn refused_held() -> Say {
        Say::Message("refused-held", vec![])
    }

    // its pitch slides, like a voice
    pub fn refused_slides() -> Say {
        Say::Message("refused-slides", vec![])
    }

    // it doesn't sound like a piano strike
    pub fn refused_no_strike() -> Say {
        Say::Message("refused-no-strike", vec![])
    }

    // not sure that was a piano strike
    pub fn refused_not_sure() -> Say {
        Say::Message("refused-not-sure", vec![])
    }

    // not a piano strike
    pub fn refused() -> Say {
        Say::Message("refused", vec![])
    }

    // cents
    pub fn tune_cents() -> Say {
        Say::Message("tune-cents", vec![])
    }

    // cents, strings apart
    pub fn tune_cents_apart() -> Say {
        Say::Message("tune-cents-apart", vec![])
    }

    // cents, still moving
    pub fn tune_cents_moving() -> Say {
        Say::Message("tune-cents-moving", vec![])
    }

    // listening
    pub fn unison_listening() -> Say {
        Say::Message("unison-listening", vec![])
    }

    // clean
    pub fn unison_clean() -> Say {
        Say::Message("unison-clean", vec![])
    }

    // beating { $rate }
    pub fn unison_beating(rate: Say) -> Say {
        Say::Message("unison-beating", vec![("rate", rate)])
    }

    // beating slowly
    pub fn unison_beating_slowly() -> Say {
        Say::Message("unison-beating-slowly", vec![])
    }

    // beating
    pub fn unison_beating_plain() -> Say {
        Say::Message("unison-beating-plain", vec![])
    }

    // { $open } of { $all } strings
    pub fn unison_open(open: Number, all: Number) -> Say {
        Say::Message("unison-open", vec![("open", Say::Number(open)), ("all", Say::Number(all))])
    }

    // equal
    pub fn target_equal() -> Say {
        Say::Message("target-equal", vec![])
    }

    // { $cents } from equal
    pub fn target_from_equal(cents: Number) -> Say {
        Say::Message("target-from-equal", vec![("cents", Say::Number(cents))])
    }

    // steady
    pub fn trace_steady() -> Say {
        Say::Message("trace-steady", vec![])
    }

    // rising { $cents } cents a second
    pub fn trace_rising(cents: Number) -> Say {
        Say::Message("trace-rising", vec![("cents", Say::Number(cents))])
    }

    // falling { $cents } cents a second
    pub fn trace_falling(cents: Number) -> Say {
        Say::Message("trace-falling", vec![("cents", Say::Number(cents))])
    }

    // Any key
    pub fn tune_any_key() -> Say {
        Say::Message("tune-any-key", vec![])
    }

    // Only { $key }
    pub fn tune_only_key(key: u8) -> Say {
        Say::Message("tune-only-key", vec![("key", Say::Key(key))])
    }

    // Picked { $key }
    pub fn tune_picked(key: u8) -> Say {
        Say::Message("tune-picked", vec![("key", Say::Key(key))])
    }

    // No keys yet
    pub fn tune_no_keys() -> Say {
        Say::Message("tune-no-keys", vec![])
    }

    // { $count } of 88 keys, { $good } in tune
    pub fn tune_keys_summary(count: usize, good: usize) -> Say {
        Say::Message("tune-keys-summary", vec![("count", Say::Count(count)), ("good", Say::Count(good))])
    }

    // { $keys }, { $key } { $cents }
    pub fn graph_curve(keys: Say, key: u8, cents: Number) -> Say {
        Say::Message("graph-curve", vec![("keys", keys), ("key", Say::Key(key)), ("cents", Say::Number(cents))])
    }

    // { $key }, { $hertz } Hz
    pub fn graph_key(key: u8, hertz: Number) -> Say {
        Say::Message("graph-key", vec![("key", Say::Key(key)), ("hertz", Say::Number(hertz))])
    }

    // { $total }, { $keys }
    pub fn graph_time(total: Say, keys: Say) -> Say {
        Say::Message("graph-time", vec![("total", total), ("keys", keys)])
    }

    // { $key }'s partials, yellow ones didn't fit
    pub fn graph_spectrum(key: u8) -> Say {
        Say::Message("graph-spectrum", vec![("key", Say::Key(key))])
    }

    // where { $key }'s partials belong
    pub fn graph_spectrum_expected(key: u8) -> Say {
        Say::Message("graph-spectrum-expected", vec![("key", Say::Key(key))])
    }

    // { $key }, { $fit } of { $of } fit, { $hertz } Hz, stiffness { $stiffness } cents
    pub fn graph_partials(key: u8, fit: usize, of: usize, hertz: Number, stiffness: Number) -> Say {
        Say::Message("graph-partials", vec![("key", Say::Key(key)), ("fit", Say::Count(fit)), ("of", Say::Count(of)), ("hertz", Say::Number(hertz)), ("stiffness", Say::Number(stiffness))])
    }

    // { $strings }, dashes are the curve, { $low } to { $high } cents
    pub fn graph_stiffness(strings: Say, low: Number, high: Number) -> Say {
        Say::Message("graph-stiffness", vec![("strings", strings), ("low", Say::Number(low)), ("high", Say::Number(high))])
    }

    // a typical piano
    pub fn graph_stiffness_typical() -> Say {
        Say::Message("graph-stiffness-typical", vec![])
    }

    // { $hertz } Hz, { $peak }
    pub fn graph_sound(hertz: usize, peak: Say) -> Say {
        Say::Message("graph-sound", vec![("hertz", Say::Count(hertz)), ("peak", peak)])
    }

    // peak { $level } dB
    pub fn graph_sound_peak(level: Number) -> Say {
        Say::Message("graph-sound-peak", vec![("level", Say::Number(level))])
    }

    // silent
    pub fn graph_sound_silent() -> Say {
        Say::Message("graph-sound-silent", vec![])
    }

    // { NUMBER($partial, type: "ordinal") ->
    //         [one] { $partial }st partial of { $key }, { $hertz } Hz
    //         [two] { $partial }nd partial of { $key }, { $hertz } Hz
    //         [few] { $partial }rd partial of { $key }, { $hertz } Hz
    //        *[other] { $partial }th partial of { $key }, { $hertz } Hz
    //     }
    pub fn graph_filtered(partial: usize, key: u8, hertz: Number) -> Say {
        Say::Message("graph-filtered", vec![("partial", Say::Count(partial)), ("key", Say::Key(key)), ("hertz", Say::Number(hertz))])
    }

    // around { $hertz } Hz
    pub fn graph_filtered_around(hertz: Number) -> Say {
        Say::Message("graph-filtered-around", vec![("hertz", Say::Number(hertz))])
    }

    // now { $now }, bar { $bar }
    pub fn graph_rises(now: Number, bar: Number) -> Say {
        Say::Message("graph-rises", vec![("now", Say::Number(now)), ("bar", Say::Number(bar))])
    }

    // sure { $sure }
    pub fn graph_decisions(sure: Number) -> Say {
        Say::Message("graph-decisions", vec![("sure", Say::Number(sure))])
    }

    // { $time }, { $unison }
    pub fn strike_detail(time: f64, unison: Say) -> Say {
        Say::Message("strike-detail", vec![("time", Say::Time(time)), ("unison", unison)])
    }

    // { NUMBER($partial, type: "ordinal") ->
    //         [one] { $partial }st
    //         [two] { $partial }nd
    //         [few] { $partial }rd
    //        *[other] { $partial }th
    //     }
    pub fn strike_partial(partial: usize) -> Say {
        Say::Message("strike-partial", vec![("partial", Say::Count(partial))])
    }

    // Before
    pub fn strike_before() -> Say {
        Say::Message("strike-before", vec![])
    }

    // After
    pub fn strike_after() -> Say {
        Say::Message("strike-after", vec![])
    }

    // Sound ignored
    pub fn decision_ignored() -> Say {
        Say::Message("decision-ignored", vec![])
    }

    // { $key }?
    pub fn decision_unsure(key: u8) -> Say {
        Say::Message("decision-unsure", vec![("key", Say::Key(key))])
    }

    // sure { $sure }, waiting for a second strike
    pub fn decision_unsure_why(sure: Number) -> Say {
        Say::Message("decision-unsure-why", vec![("sure", Say::Number(sure))])
    }

    // { $key } again
    pub fn decision_again(key: u8) -> Say {
        Say::Message("decision-again", vec![("key", Say::Key(key))])
    }

    // same strike, kept the first reading
    pub fn decision_again_why() -> Say {
        Say::Message("decision-again-why", vec![])
    }

    // { $key } taken
    pub fn decision_taken(key: u8) -> Say {
        Say::Message("decision-taken", vec![("key", Say::Key(key))])
    }

    // { $key } taken, both strikes
    pub fn decision_taken_both(key: u8) -> Say {
        Say::Message("decision-taken-both", vec![("key", Say::Key(key))])
    }

    // sure { $sure }, { $partials }
    pub fn decision_taken_why(sure: Number, partials: Say) -> Say {
        Say::Message("decision-taken-why", vec![("sure", Say::Number(sure)), ("partials", partials)])
    }

    // { $why }. Needed { $needed }%
    pub fn decision_weighed(why: Say, needed: Number) -> Say {
        Say::Message("decision-weighed", vec![("why", why), ("needed", Say::Number(needed))])
    }

    // { $why }. Needed { $needed }%, also { $others }
    pub fn decision_weighed_others(why: Say, needed: Number, others: Vec<Say>) -> Say {
        Say::Message("decision-weighed-others", vec![("why", why), ("needed", Say::Number(needed)), ("others", Say::Series(others))])
    }

    // { $key } { $share }%
    pub fn decision_other(key: u8, share: Number) -> Say {
        Say::Message("decision-other", vec![("key", Say::Key(key)), ("share", Say::Number(share))])
    }

    // { $table ->
    //         [none] Targets come from equal temperament with no stretch, not from this piano's own strings.
    //         [light] Targets come from the light stretch table, not from this piano's own strings.
    //        *[medium] Targets come from the medium stretch table, not from this piano's own strings.
    //     }
    pub fn banner_table(table: &'static str) -> Say {
        Say::Message("banner-table", vec![("table", Say::Word(one_of(table, &["none", "light", "medium"])))])
    }

    // Use its curve
    pub fn banner_table_button() -> Say {
        Say::Message("banner-table-button", vec![])
    }

    // The pitch raise needs a before pass of this visit. Sweep the piano first.
    pub fn banner_raise_needs_sweep() -> Say {
        Say::Message("banner-raise-needs-sweep", vec![])
    }

    // Pitch raise: zero on { $key } is { $over } of its target. It was { $before }.
    pub fn banner_raise(key: u8, over: Say, before: Say) -> Say {
        Say::Message("banner-raise", vec![("key", Say::Key(key)), ("over", over), ("before", before)])
    }

    // Pitch raise: zero on { $key } is { $over } of its target, the most allowed. It was { $before }.
    pub fn banner_raise_most(key: u8, over: Say, before: Say) -> Say {
        Say::Message("banner-raise-most", vec![("key", Say::Key(key)), ("over", over), ("before", before)])
    }

    // Pitch raise: zero on { $key } is its target. It was { $before }.
    pub fn banner_raise_none(key: u8, before: Say) -> Say {
        Say::Message("banner-raise-none", vec![("key", Say::Key(key)), ("before", before)])
    }

    // Pitch raise: zero on { $key } is its target, the most allowed. It was { $before }.
    pub fn banner_raise_none_most(key: u8, before: Say) -> Say {
        Say::Message("banner-raise-none-most", vec![("key", Say::Key(key)), ("before", before)])
    }

    // Plan
    pub fn banner_plan_button() -> Say {
        Say::Message("banner-plan-button", vec![])
    }

    // The tuning curve isn't locked. Lock it on Sweep so targets come from the strings you measured.
    pub fn banner_lock() -> Say {
        Say::Message("banner-lock", vec![])
    }

    // The tuning curve isn't locked. Sweep the piano first so targets come from its own strings.
    pub fn banner_sweep() -> Say {
        Say::Message("banner-sweep", vec![])
    }

    // Sweep
    pub fn banner_sweep_button() -> Say {
        Say::Message("banner-sweep-button", vec![])
    }
}
