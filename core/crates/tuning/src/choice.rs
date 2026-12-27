//! One shape for every list of methods to choose from.

/// Declares an enum of methods: `Variant: "id", "whose it is"`. The first is the default. What the app calls each and says about it is
/// in `words/en/methods.ftl`.
macro_rules! choices {
    (
        $(#[$meta:meta])*
        $name:ident {
            $(#[$first_meta:meta])*
            $first:ident: $first_id:literal, $first_credit:literal;
            $( $(#[$variant_meta:meta])* $variant:ident: $id:literal, $credit:literal; )*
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

            /// Whose method it is, never shown; empty when there is no one to name.
            pub fn credit(self) -> &'static str {
                match self { $name::$first => $first_credit, $($name::$variant => $credit),* }
            }
        }
    };
}
pub(crate) use choices;
