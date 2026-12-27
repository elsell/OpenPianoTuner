//! Asking first. What can't be undone is asked about in the platform's own dialog, wherever it is tapped, and happens only after a yes.
//! A screen just names the action.

use crate::business::Entry;
use crate::business::Payment;
use crate::generated::Action;
use crate::words::{Say, say};
use crate::{Core, Effect};

/// What a dialog asks. The app shows it over everything and calls `act` with `app.answer`.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub title: String,
    /// May be empty.
    pub text: String,
    /// What the button that does it says, and the one that leaves everything as it is.
    pub yes: String,
    pub no: String,
    /// Something is lost, so the button that does it is marked the way the platform marks that.
    pub destroys: bool,
}

impl Core {
    /// Asks about this action when it can't be undone, and keeps it until the answer. False when there is nothing to ask.
    pub(crate) fn asks_first(&mut self, action: &Action) -> bool {
        let Some((title, text, yes)) = self.question(action) else { return false };
        let no = if matches!(action, Action::InvoiceCancel) { say::ask_invoice_cancel_no() } else { say::ask_no() };
        let word = |s: Say| self.words.say(&s);
        let question = Question { title: word(title), text: word(text), yes: word(yes), no: word(no), destroys: !matches!(action, Action::PianoStartVisit | Action::SettingsSignOut) };
        self.asked = Some(action.clone());
        self.effects.push(Effect::Ask(question));
        true
    }
    /// The title, what happens, and the button that does it.
    fn question(&self, action: &Action) -> Option<(Say, Say, Say)> {
        Some(match action {
            Action::ClientsDelete => {
                let name = self.client_name();
                (if name.is_empty() { say::ask_client_nameless() } else { say::ask_client(&name) }, say::ask_client_text(), say::ask_delete())
            }
            Action::PhotoDelete => (say::ask_photo(), say::ask_gone(), say::ask_delete()),
            Action::InvoiceDelete => (say::ask_invoice(), say::ask_gone(), say::ask_delete()),
            Action::InvoiceCancel => (say::ask_invoice_cancel(), say::ask_invoice_cancel_text(), say::ask_invoice_cancel_yes()),
            Action::PaymentRemove => {
                let is_back = self.store.get::<Payment>(self.payment_on_desk()).is_some_and(|p| !p.back_of.is_empty());
                (if is_back { say::ask_refund() } else { say::ask_payment() }, self.what_goes(), say::ask_delete())
            }
            Action::PriceRemove => (say::ask_price(), say::ask_price_text(), say::ask_remove()),
            // an empty line is no loss
            Action::LineRemove => {
                let line = self.line_on_desk().filter(|l| l.amount != 0 || !l.text.trim().is_empty())?;
                let what = line.text.trim();
                (if what.is_empty() { say::ask_line_nameless() } else { say::ask_line(what) }, Say::Nothing, say::ask_line_yes())
            }
            Action::PastUndo { id } => (say::ask_list(), say::ask_list_text(say::visits(self.store.get::<Entry>(id)?.visits_made())), say::ask_list_yes()),
            Action::PianoStartVisit => (say::ask_visit(), say::ask_visit_text(), say::ask_visit_yes()),
            Action::SweepRestart if self.sweep.has_strikes() => (say::ask_sweep(), say::ask_sweep_text(), say::ask_sweep_yes()),
            Action::SettingsSignOut => (say::ask_sign_out(), say::ask_sign_out_text(), say::ask_sign_out_yes()),
            _ => return None,
        })
    }
}
