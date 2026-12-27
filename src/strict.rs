use crate::messages;
// Validate before constructing a serde_json::Value, which would overwrite duplicate keys.
use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use std::collections::HashSet;
struct Check<'a> {
    left: &'a mut usize,
    depth: u8,
}
impl<'de> DeserializeSeed<'de> for Check<'_> {
    type Value = ();
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<(), D::Error> {
        if self.depth > 64 || *self.left == 0 {
            return Err(de::Error::custom(messages::JSON_LIMITS));
        }
        *self.left -= 1;
        d.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Check<'_> {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(messages::VALID_JSON)
    }
    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        Ok(())
    }
    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        Ok(())
    }
    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        Ok(())
    }
    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        Ok(())
    }
    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }
    fn visit_str<E: de::Error>(self, s: &str) -> Result<(), E> {
        if s.len() > 8388608 || s.contains('\0') {
            return Err(E::custom(messages::JSON_STRING));
        }
        Ok(())
    }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<(), A::Error> {
        let mut n = 0;
        while a
            .next_element_seed(Check {
                left: self.left,
                depth: self.depth + 1,
            })?
            .is_some()
        {
            n += 1;
            if n > 20000 {
                return Err(de::Error::custom(messages::JSON_ARRAY));
            }
        }
        Ok(())
    }
    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<(), A::Error> {
        let mut keys = HashSet::new();
        while let Some(k) = a.next_key::<String>()? {
            if k.len() > 4096 || keys.len() >= 20000 {
                return Err(de::Error::custom(messages::JSON_OBJECT));
            }
            if !keys.insert(k) {
                return Err(de::Error::custom(messages::DUPLICATE_KEY));
            }
            a.next_value_seed(Check {
                left: self.left,
                depth: self.depth + 1,
            })?;
        }
        Ok(())
    }
}
pub fn validate(b: &[u8], left: &mut usize) -> serde_json::Result<()> {
    let mut d = serde_json::Deserializer::from_slice(b);
    Check { left, depth: 0 }.deserialize(&mut d)?;
    d.end()
}
