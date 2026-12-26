//! One shape for every list of methods to choose from.

/// Declares an enum of methods with its texts: `Variant: "id", "title", "credit", "explanation"`. The first is the default.
macro_rules! choices {
    (
        $(#[$meta:meta])*
        $name:ident {
            $(#[$first_meta:meta])*
            $first:ident: $first_id:literal, $first_title:literal, $first_credit:literal, $first_text:literal;
            $( $(#[$variant_meta:meta])* $variant:ident: $id:literal, $title:literal, $credit:literal, $text:literal; )*
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
        pub enum $name {
            $(#[$first_meta])* #[default] $first,
            $( $(#[$variant_meta])* $variant, )*
        }

        impl $name {
            /// Every choice, in the order to list them. The first is the default.
            pub const ALL: [$name; [$first_id, $($id),*].len()] = [$name::$first, $($name::$variant),*];

            /// Short name for saved data; never changes.
            pub fn id(self) -> &'static str {
                match self { $name::$first => $first_id, $($name::$variant => $id),* }
            }

            /// The choice with this id.
            pub fn from_id(id: &str) -> Option<$name> {
                $name::ALL.into_iter().find(|choice| choice.id() == id)
            }

            /// What to call it on screen.
            pub fn title(self) -> &'static str {
                match self { $name::$first => $first_title, $($name::$variant => $title),* }
            }

            /// Whose method it is; empty when there is no one to name.
            pub fn credit(self) -> &'static str {
                match self { $name::$first => $first_credit, $($name::$variant => $credit),* }
            }

            /// What it does, in a sentence or two for a working tuner.
            pub fn explanation(self) -> &'static str {
                match self { $name::$first => $first_text, $($name::$variant => $text),* }
            }
        }
    };
}
pub(crate) use choices;
