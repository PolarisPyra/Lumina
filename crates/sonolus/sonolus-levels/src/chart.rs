//! Level documents as editable entity lists.
//!
//! A [`Chart`] holds a level's entities as their parsed JSON, so fields an editor does not know
//! survive unchanged and numbers it does not touch keep their literal. An unedited chart saves
//! as the exact text it was read from.

// Rust guideline compliant 2026-10-09

use std::borrow::Cow;
use std::collections::HashMap;

use crate::document::{Number, Object, Text, Value};
use crate::error::LevelError;
/// Room reserved in the JSON output for each entity, in bytes.
const ENTITY_LENGTH_ESTIMATE: usize = 400;
/// Entity names are hexadecimal numbers.
const NAME_RADIX: u32 = 16;

/// Rules an engine applies to new or modified levels.
pub trait Engine {
    /// Creates the engine's starting entities.
    fn initial() -> Vec<Entity>;
    /// Updates engine-specific derived entities before export.
    fn prepare(entities: &mut Vec<Entity>);
}

/// Preserves all archetypes without interpreting them.
#[derive(Debug, Clone)]
pub struct Generic;

impl Engine for Generic {
    fn initial() -> Vec<Entity> {
        Vec::new()
    }
    fn prepare(_: &mut Vec<Entity>) {}
}

/// A document with no engine-specific transformations.
pub type Chart = Level<Generic>;

/// One level entity: an archetype, data fields and an optional name others refer to it by.
#[derive(Debug, Clone, PartialEq)]
pub struct Entity(Object);

/// A data field's value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Datum<'a> {
    /// A number.
    Number(f64),
    /// A reference to the entity with this name.
    Reference(&'a Text),
}

impl Entity {
    /// An entity of `archetype` with no fields.
    #[must_use]
    pub fn new(archetype: &str) -> Self {
        let mut object = Object::new();
        object.insert("archetype", Value::String(Text::new(archetype)));
        object.insert("data", Value::Array(Vec::new()));
        Self(object)
    }

    fn from_value(value: Value) -> Result<Self, LevelError> {
        let Value::Object(object) = value else {
            return Err(LevelError::Shape("an entity is not an object"));
        };
        if object.get("archetype").and_then(Value::as_str).is_none() {
            return Err(LevelError::Shape("an entity has no archetype"));
        }
        match object.get("data") {
            None | Some(Value::Array(_)) => Ok(Self(object)),
            Some(_) => Err(LevelError::Shape("entity data is not an array")),
        }
    }

    /// The archetype name.
    #[must_use]
    pub fn archetype(&self) -> Cow<'_, str> {
        self.0
            .get("archetype")
            .and_then(Value::as_str)
            .unwrap_or_default()
    }

    /// Whether the archetype is exactly `name`.
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        matches!(self.0.get("archetype"), Some(Value::String(s)) if s.text() == name)
    }

    /// Changes the archetype.
    pub fn set_archetype(&mut self, archetype: &str) {
        if !self.is(archetype) {
            self.0
                .insert("archetype", Value::String(Text::new(archetype)));
        }
    }

    /// The name other entities refer to this one by.
    #[must_use]
    pub fn name(&self) -> Option<&Text> {
        match self.0.get("name") {
            Some(Value::String(s)) => Some(s),
            _ => None,
        }
    }

    /// Sets or clears the name.
    pub fn set_name(&mut self, name: Option<&str>) {
        match name {
            Some(name) if self.name().is_some_and(|s| s.text() == name) => {}
            Some(name) => self.0.insert("name", Value::String(Text::new(name))),
            None => {
                self.0.remove("name");
            }
        }
    }

    fn data(&self) -> &[Value] {
        self.0
            .get("data")
            .and_then(Value::as_array)
            .unwrap_or_default()
    }

    fn data_mut(&mut self) -> &mut Vec<Value> {
        if !matches!(self.0.get("data"), Some(Value::Array(_))) {
            self.0.insert("data", Value::Array(Vec::new()));
        }
        match self.0.get_mut("data") {
            Some(Value::Array(items)) => items,
            _ => unreachable!("data was just made an array"),
        }
    }

    fn position(&self, field: &str) -> Option<usize> {
        self.data().iter().position(|entry| {
            matches!(entry.as_object().and_then(|o| o.get("name")), Some(Value::String(s)) if s.text() == field)
        })
    }

    fn entry(&self, field: &str) -> Option<&Object> {
        self.position(field)
            .and_then(|i| self.data()[i].as_object())
    }

    /// Every data field in document order.
    pub fn fields(&self) -> impl Iterator<Item = (Cow<'_, str>, Option<Datum<'_>>)> {
        self.data()
            .iter()
            .filter_map(Value::as_object)
            .map(|entry| {
                let name = entry
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let datum = match (entry.get("value"), entry.get("ref")) {
                    (Some(v), _) => v.as_f64().map(Datum::Number),
                    (None, Some(Value::String(s))) => Some(Datum::Reference(s)),
                    _ => None,
                };
                (name, datum)
            })
    }

    /// The number in `field`, if it holds one.
    #[must_use]
    pub fn number(&self, field: &str) -> Option<f64> {
        self.entry(field)?.get("value")?.as_f64()
    }

    /// The number in `field`, or `default` when absent.
    #[must_use]
    pub fn number_or(&self, field: &str, default: f64) -> f64 {
        self.number(field).unwrap_or(default)
    }

    /// The name `field` refers to.
    #[must_use]
    pub fn reference(&self, field: &str) -> Option<&Text> {
        match self.entry(field)?.get("ref")? {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// Sets `field` to `value`, keeping its literal when it already reads as `value`.
    pub fn set_number(&mut self, field: &str, value: f64) {
        if self.number(field) == Some(value) {
            return;
        }
        self.put(field, "value", Value::Number(Number::new(value)));
    }

    /// Sets `field` to `value` unless it is absent and `value` is its `default`.
    #[expect(clippy::float_cmp, reason = "Only exact defaults may be omitted")]
    pub fn set_number_or(&mut self, field: &str, value: f64, default: f64) {
        if self.position(field).is_some() || value != default {
            self.set_number(field, value);
        }
    }

    /// Points `field` at the entity named `name`, or removes it.
    pub fn set_reference(&mut self, field: &str, name: Option<&str>) {
        match name {
            None => self.remove(field),
            Some(name) if self.reference(field).is_some_and(|s| s.text() == name) => {}
            Some(name) => self.put(field, "ref", Value::String(Text::new(name))),
        }
    }

    fn put(&mut self, field: &str, key: &str, value: Value) {
        if let Some(i) = self.position(field)
            && let Value::Object(entry) = &mut self.data_mut()[i]
        {
            entry.remove(if key == "ref" { "value" } else { "ref" });
            entry.insert(key, value);
            return;
        }
        let mut entry = Object::new();
        entry.insert("name", Value::String(Text::new(field)));
        entry.insert(key, value);
        self.data_mut().push(Value::Object(entry));
    }

    /// Removes `field`.
    pub fn remove(&mut self, field: &str) {
        if let Some(i) = self.position(field) {
            self.data_mut().remove(i);
        }
    }

    fn write(&self, out: &mut String) {
        self.0.write(out);
    }
}

/// A level: its entities and the other top-level members, such as `bgmOffset`.
#[derive(Debug, Clone)]
pub struct Level<E> {
    engine: std::marker::PhantomData<E>,
    root: Object,
    entities: Vec<Entity>,
    source: Option<String>,
}

impl<E: Engine> Level<E> {
    /// Parses level data.
    ///
    /// # Errors
    ///
    /// Returns [`LevelError::Parse`] for invalid JSON and [`LevelError::Shape`] when the JSON is
    /// not a level: an object with an `entities` array of objects with archetypes.
    pub fn parse(text: &str) -> Result<Self, LevelError> {
        let Value::Object(mut root) = Value::parse(text)? else {
            return Err(LevelError::Shape("the level is not an object"));
        };
        let Some(Value::Array(items)) = root.get_mut("entities") else {
            return Err(LevelError::Shape("the level has no entities array"));
        };
        // Keep the member's slot so it is written back where it was.
        let items = std::mem::take(items);
        let entities = items
            .into_iter()
            .map(Entity::from_value)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            engine: std::marker::PhantomData,
            root,
            entities,
            source: Some(text.to_owned()),
        })
    }

    /// Creates a level with the selected engine’s initial entities.
    #[must_use]
    pub fn new() -> Self {
        let mut root = Object::new();
        root.insert("bgmOffset", Value::Number(Number::new(0.0)));
        root.insert("entities", Value::Null);
        Self {
            engine: std::marker::PhantomData,
            root,
            entities: E::initial(),
            source: None,
        }
    }

    /// Seconds the audio leads level time by.
    #[must_use]
    pub fn bgm_offset(&self) -> f64 {
        self.root
            .get("bgmOffset")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    }

    /// Sets the audio offset.
    #[expect(clippy::float_cmp, reason = "Even tiny offset edits must be retained")]
    pub fn set_bgm_offset(&mut self, offset: f64) {
        if self.bgm_offset() != offset {
            self.root
                .insert("bgmOffset", Value::Number(Number::new(offset)));
            self.source = None;
        }
    }

    /// The entities in document order.
    #[must_use]
    pub fn entities(&self) -> &[Entity] {
        &self.entities
    }

    /// The entities, for editing; marks the chart edited.
    pub fn entities_mut(&mut self) -> &mut Vec<Entity> {
        self.source = None;
        &mut self.entities
    }

    /// Whether the chart differs from the text it was read from.
    #[must_use]
    pub const fn is_edited(&self) -> bool {
        self.source.is_none()
    }

    /// Entity indices by name.
    #[must_use]
    pub fn names(&self) -> HashMap<&str, usize> {
        self.entities
            .iter()
            .enumerate()
            .filter_map(|(i, e)| Some((e.name()?.raw(), i)))
            .collect()
    }

    /// Writes the level, regenerating the entities the export step derives.
    ///
    /// An unedited chart is written as the text it was read from.
    pub fn save(&mut self) -> String {
        if let Some(source) = &self.source {
            return source.clone();
        }
        E::prepare(&mut self.entities);
        let text = self.to_json();
        self.source = Some(text.clone());
        text
    }

    /// The level as JSON, as it stands; derived entities are not refreshed.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::with_capacity(self.entities.len() * ENTITY_LENGTH_ESTIMATE);
        out.push('{');
        for (i, (key, value)) in self.root.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('"');
            out.push_str(key.raw());
            out.push_str("\":");
            if key.text() == "entities" {
                out.push('[');
                for (j, entity) in self.entities.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    entity.write(&mut out);
                }
                out.push(']');
            } else {
                value.write(&mut out);
            }
        }
        out.push('}');
        out
    }
}

impl<E: Engine> Default for Level<E> {
    fn default() -> Self {
        Self::new()
    }
}

/// A name no entity in `entities` has: one more than the largest hexadecimal name.
#[must_use]
pub fn fresh_name(entities: &[Entity]) -> u64 {
    entities
        .iter()
        .filter_map(|e| u64::from_str_radix(e.name()?.raw(), NAME_RADIX).ok())
        .max()
        .map_or(1, |n| n + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_keep_untouched_literals() {
        let text = r##"{"bgmOffset":0.0,"entities":[{"archetype":"NormalTapNote","data":[{"name":"#BEAT","value":1.50},{"name":"lane","value":-0}],"name":"a"}]}"##;
        let mut chart = Chart::parse(text).unwrap();
        assert_eq!(chart.save(), text);
        let note = &mut chart.entities_mut()[0];
        note.set_number("#BEAT", 1.5);
        note.set_number("lane", 2.0);
        note.set_number_or("size", 1.5, 1.5);
        note.set_reference("next", Some("b"));
        assert_eq!(note.number("lane"), Some(2.0));
        assert_eq!(note.reference("next").map(Text::raw), Some("b"));
        assert_eq!(
            chart.to_json(),
            r##"{"bgmOffset":0.0,"entities":[{"archetype":"NormalTapNote","data":[{"name":"#BEAT","value":1.50},{"name":"lane","value":2},{"name":"next","ref":"b"}],"name":"a"}]}"##
        );
    }

    #[test]
    fn edits_preserve_custom_fields_and_root_order() {
        let input = r#"{"entities":[{"archetype":"Connector","data":[{"name":"x","value":1,"extra":1.000e3},{"name":"custom","ref":"abc"}]}],"meta":true}"#;
        let mut level = Chart::parse(input).unwrap();
        level.entities_mut()[0].set_number("x", 2.0);
        assert_eq!(level.save(), input.replace("value\":1", "value\":2"));
    }

    #[test]
    fn rejects_non_levels() {
        assert!(Chart::parse("[]").is_err());
        assert!(Chart::parse(r#"{"entities":[1]}"#).is_err());
        assert!(Chart::parse(r#"{"entities":[{"data":[]}]}"#).is_err());
    }

    #[test]
    fn fresh_names_follow_hex_maximum() {
        let mut a = Entity::new("X");
        a.set_name(Some("1f"));
        assert_eq!(fresh_name(&[a, Entity::new("Y")]), 0x20);
    }
}
