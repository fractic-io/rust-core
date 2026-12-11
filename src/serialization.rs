use fractic_server_error::define_critical_error;

define_critical_error!(
    DeterministicDisplayFailed,
    "Could not serialise a {type_name} for its Display.",
    { type_name: &str }
);

// Implements fmt::Display for the given type, outputing a kind of 'ID' string
// built deterministically from the type's serde serialization.
//
// Some examples of what these IDs look like:
// - ProductCode("example") -> "example"
// - SimpleEnum::VariantA -> "VariantA"
// - SimpleEnum::VariantB("with spaces") -> "VariantB_with-spaces"
// - ComplexEnum::VariantB { id: 42, name: "test".to_string() } -> "VariantB_{id_42,name_test}"
#[macro_export]
macro_rules! impl_deterministic_display_from_serde {
	(@logic_result $self_expr:expr, $type:ty) => {
		::serde_json::to_string($self_expr)
			// If string, remove surrounding quotes.
			.map(|s| {
				if s.starts_with('"') && s.ends_with('"') {
					s[1..s.len() - 1].to_string()
				} else {
					s
				}
			})
			// If map, remove surrounding braces.
			.map(|s| {
				if s.starts_with('{') && s.ends_with('}') {
					s[1..s.len() - 1].to_string()
				} else {
					s
				}
			})
			// Replace special characters.
			.map(|s| {
				s.replace('\\', "~")
					.replace('"', "")
					.replace(':', "_")
					.replace(' ', "-")
					.to_string()
			})
			.map_err(|e| {
				// `fmt::Error` carries nothing; building the error records it.
				$crate::DeterministicDisplayFailed::with_debug(stringify!($type), &e);
				::std::fmt::Error
			})
	};
    ($type:ty) => {
        impl ::std::fmt::Display for $type {
            fn fmt(&self, f: &mut ::std::fmt::Formatter) -> ::std::fmt::Result {
				{
					let s = $crate::impl_deterministic_display_from_serde!(@logic_result self, $type)?;
					s.fmt(f)
				}
            }
        }
    };
    ($type:ty, $fn_name:ident) => {
        impl $type {
            pub fn $fn_name(&self) -> ::std::string::String {
				match $crate::impl_deterministic_display_from_serde!(@logic_result self, $type) {
					Ok(s) => s,
					Err(_) => ::std::string::String::new(),
				}
            }
        }
    };
    ($type:ty, $trait:path, $fn_name:ident) => {
        impl $trait for $type {
            fn $fn_name(&self) -> ::std::string::String {
				match $crate::impl_deterministic_display_from_serde!(@logic_result self, $type) {
					Ok(s) => s,
					Err(_) => ::std::string::String::new(),
				}
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use std::{
        fmt::Write as _,
        sync::{Arc, Mutex},
    };

    use fractic_server_error::{install_error_sink, ErrorKind, ErrorOrigin, ErrorRecord};
    use serde::{ser::Error as _, Deserialize, Serialize, Serializer};

    use super::DeterministicDisplayFailed;

    struct Unserialisable;

    impl Serialize for Unserialisable {
        fn serialize<S: Serializer>(&self, _: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom("no JSON form"))
        }
    }

    impl_deterministic_display_from_serde!(Unserialisable);

    #[test]
    fn a_failed_serialisation_is_recorded_as_a_critical_error() {
        let seen: Arc<Mutex<Vec<ErrorRecord>>> = Default::default();
        let sink_seen = seen.clone();
        install_error_sink(ErrorOrigin::default(), move |record| {
            sink_seen.lock().unwrap().push(record)
        });

        let mut out = String::new();
        assert!(write!(out, "{}", Unserialisable).is_err());

        let records = seen.lock().unwrap();
        let record = records
            .iter()
            .find(|r| r.fingerprint == DeterministicDisplayFailed::FINGERPRINT)
            .expect("the failure is recorded");
        assert_eq!(record.kind, ErrorKind::Critical);
        assert_eq!(
            record.message,
            "Could not serialise a Unserialisable for its Display."
        );
        assert!(record.debug.as_deref().unwrap().contains("no JSON form"));
    }

    #[derive(Serialize, Deserialize, Debug)]
    struct ProductCode(String);

    impl_deterministic_display_from_serde!(ProductCode);

    #[derive(Serialize, Deserialize, Debug)]
    #[serde(rename_all = "lowercase")]
    enum SimpleEnum {
        First,
        #[serde(rename = "renamed_value")]
        Second,
        Third,
    }

    impl_deterministic_display_from_serde!(SimpleEnum);

    #[derive(Serialize, Deserialize, Debug)]
    enum ComplexEnum {
        VariantA,
        VariantB { id: i32, name: String },
        VariantC(Vec<String>),
    }

    impl_deterministic_display_from_serde!(ComplexEnum);

    #[test]
    fn test_display_removes_surrounding_quotes_struct() {
        let code = ProductCode("example".to_string());
        assert_eq!(code.to_string(), "example");
    }

    #[test]
    fn test_display_preserves_internal_escaped_quotes_struct() {
        let code = ProductCode("ex\"ample".to_string());
        assert_eq!(code.to_string(), "ex~ample");
    }

    #[test]
    fn test_display_handles_empty_string_struct() {
        let code = ProductCode("".to_string());
        assert_eq!(code.to_string(), "");
    }

    #[test]
    fn test_display_simple_enum() {
        assert_eq!(SimpleEnum::First.to_string(), "first");
        assert_eq!(SimpleEnum::Second.to_string(), "renamed_value");
        assert_eq!(SimpleEnum::Third.to_string(), "third");
    }

    #[test]
    fn test_display_complex_enum() {
        let variant_a = ComplexEnum::VariantA;
        assert_eq!(variant_a.to_string(), "VariantA");

        let variant_b = ComplexEnum::VariantB {
            id: 42,
            name: "test".to_string(),
        };
        assert_eq!(variant_b.to_string(), "VariantB_{id_42,name_test}");

        let variant_c = ComplexEnum::VariantC(vec!["one".to_string(), "two".to_string()]);
        assert_eq!(variant_c.to_string(), "VariantC_[one,two]");
    }

    #[test]
    fn test_display_handles_special_characters_struct() {
        let code = ProductCode("text with \n newlines and \t tabs".to_string());
        assert_eq!(code.to_string(), "text-with-~n-newlines-and-~t-tabs");
    }
}
