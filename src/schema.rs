//! JSON Schema helpers for unsigned Rust integers.
//!
//! JSON Schema has an `integer` type but no standard `uint*` formats. Schemars
//! emits those formats by default, which causes warnings in strict consumers.

use schemars::{json_schema, Schema, SchemaGenerator};

pub fn unsigned_integer(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "type": "integer",
        "minimum": 0
    })
}

pub fn nullable_unsigned_integer(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [
            { "type": "integer", "minimum": 0 },
            { "type": "null" }
        ]
    })
}

pub fn u8_integer(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "type": "integer",
        "minimum": 0,
        "maximum": u8::MAX
    })
}

pub fn u16_integer(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "type": "integer",
        "minimum": 0,
        "maximum": u16::MAX
    })
}

pub fn nullable_u16_integer(_: &mut SchemaGenerator) -> Schema {
    json_schema!({
        "anyOf": [
            {
                "type": "integer",
                "minimum": 0,
                "maximum": u16::MAX
            },
            { "type": "null" }
        ]
    })
}
