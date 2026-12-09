//! A deliberately small schema DSL. Models never supply executable SQL.
//! Rust validates identifiers/types/references and compiles additive DDL inside
//! a fresh, server-chosen schema. No arbitrary expressions, URLs or functions.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub summary: String,
    #[serde(default)]
    pub assumptions: Vec<String>,
    #[serde(default)]
    pub tables: Vec<Table>,
    #[serde(default)]
    pub target_schema: Option<String>,
    #[serde(default)]
    pub changes: Vec<Change>,
    #[serde(default)]
    pub reply: Option<String>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Change {
    AddColumn { schema: String, table: String, column: Column },
    CreateIndex { schema: String, table: String, columns: Vec<String> },
}
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Catalog { pub schemas: Vec<String>, pub columns: Vec<ExistingColumn>, pub constraints: Vec<String>, pub indexes: Vec<String> }
#[derive(Clone, Serialize, Deserialize)]
pub struct ExistingColumn { pub schema: String, pub table: String, pub column: String, pub kind: String, pub nullable: bool, pub default_value: String }
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
    #[serde(default)]
    pub indexes: Vec<Vec<String>>,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Column {
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub nullable: bool,
    #[serde(default)]
    pub primary_key: bool,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub default: Option<DefaultValue>,
    #[serde(default)]
    pub reference: Option<Reference>,
}
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Uuid, Text, Integer, Bigint, Boolean, Numeric, Timestamp, Jsonb }
impl Kind {
    fn sql(&self) -> &'static str {
        match self {
            Self::Uuid => "uuid", Self::Text => "text", Self::Integer => "integer",
            Self::Bigint => "bigint", Self::Boolean => "boolean", Self::Numeric => "numeric(18, 2)",
            Self::Timestamp => "timestamp with time zone", Self::Jsonb => "jsonb",
        }
    }
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DefaultValue { Uuid, Now, True, False }
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Reference { pub table: String, pub column: String }

pub fn identifier(value: &str) -> Result<String, String> {
    if value.is_empty() || value.len() > 48 || !value.as_bytes()[0].is_ascii_lowercase()
        || !value.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_') {
        return Err("Use lowercase SQL identifiers of 1–48 letters, digits or underscores, beginning with a letter".into());
    }
    Ok(format!("\"{value}\""))
}

#[cfg(test)]
pub fn compile(plan: &Plan, namespace: &str) -> Result<Vec<String>, String> {
    compile_with_catalog(plan, namespace, &Catalog::default())
}

pub fn compile_with_catalog(plan: &Plan, namespace: &str, catalog: &Catalog) -> Result<Vec<String>, String> {
    let target = plan.target_schema.as_deref().unwrap_or(namespace);
    if target != namespace && !catalog.schemas.iter().any(|s| s == target) { return Err("Target schema was not inspected".into()); }
    if target.starts_with("pg_") || target == "information_schema" { return Err("System schemas are never writable".into()); }
    let schema = identifier(target)?;
    if !namespace.starts_with("mosh_") { return Err("A fresh mosh_ namespace is required".into()); }
    if plan.summary.trim().is_empty() || plan.summary.len() > 4000 || plan.assumptions.len() > 16
        || plan.assumptions.iter().any(|s| s.len() > 2000) || (plan.tables.is_empty() && plan.changes.is_empty()) || plan.tables.len() > 12 || plan.changes.len() > 12 || plan.reply.as_ref().is_some_and(|s| s.len() > 6000) {
        return Err("Plan must contain a summary and 1–12 tables, with bounded assumptions".into());
    }
    let mut names = HashSet::new();
    let mut statements = if target == namespace && !plan.tables.is_empty() { vec![format!("CREATE SCHEMA {schema};")] } else { vec![] };
    for table in &plan.tables {
        let name = identifier(&table.name)?;
        if catalog.columns.iter().any(|c| c.schema == target && c.table == table.name) { return Err("A proposed new table already exists; use additive changes".into()); }
        if !names.insert(&table.name) || table.columns.is_empty() || table.columns.len() > 24 || table.indexes.len() > 6 {
            return Err("Duplicate table or table exceeds the column/index limits".into());
        }
        if table.columns.iter().filter(|c| c.primary_key).count() != 1 {
            return Err("Every table requires exactly one primary key".into());
        }
        let mut column_names = HashSet::new();
        let mut columns = Vec::new();
        for column in &table.columns {
            let column_name = identifier(&column.name)?;
            if !column_names.insert(&column.name) || (column.primary_key && column.nullable) {
                return Err("Duplicate column or nullable primary key".into());
            }
            let default = match &column.default {
                None => "",
                Some(DefaultValue::Uuid) if column.kind == Kind::Uuid => " DEFAULT pg_catalog.gen_random_uuid()",
                Some(DefaultValue::Now) if column.kind == Kind::Timestamp => " DEFAULT CURRENT_TIMESTAMP",
                Some(DefaultValue::True) if column.kind == Kind::Boolean => " DEFAULT true",
                Some(DefaultValue::False) if column.kind == Kind::Boolean => " DEFAULT false",
                _ => return Err("Default value is incompatible with the column type".into()),
            };
            columns.push(format!("  {column_name} {}{}{}{}{}", column.kind.sql(),
                if column.nullable { "" } else { " NOT NULL" }, default,
                if column.primary_key { " PRIMARY KEY" } else { "" },
                if column.unique && !column.primary_key { " UNIQUE" } else { "" }));
        }
        statements.push(format!("CREATE TABLE {schema}.{name} (\n{}\n);", columns.join(",\n")));
    }
    // References are added only after every new table exists. They can never
    // point outside this plan or alter an existing table in another schema.
    for table in &plan.tables {
        let table_name = identifier(&table.name)?;
        for column in &table.columns {
            if let Some(reference) = &column.reference {
                let target = plan.tables.iter().find(|t| t.name == reference.table)
                    .and_then(|t| t.columns.iter().find(|c| c.name == reference.column))
                    .ok_or("Foreign key target is not part of this plan")?;
                if !(target.primary_key || target.unique) || column.kind != target.kind {
                    return Err("Foreign key requires a type-compatible unique target".into());
                }
                statements.push(format!("ALTER TABLE {schema}.{table_name} ADD FOREIGN KEY ({}) REFERENCES {schema}.{} ({});",
                    identifier(&column.name)?, identifier(&reference.table)?, identifier(&reference.column)?));
            }
        }
        let mut indexes = table.indexes.clone();
        for column in &table.columns {
            if column.reference.is_some() && !indexes.iter().any(|columns| columns.first() == Some(&column.name)) {
                indexes.push(vec![column.name.clone()]);
            }
        }
        for columns in indexes {
            if columns.is_empty() || columns.len() > 4 { return Err("Indexes require 1–4 columns".into()); }
            let mut seen = HashSet::new();
            for name in &columns {
                if !seen.insert(name) || !table.columns.iter().any(|c| &c.name == name) { return Err("Invalid index column".into()); }
            }
            let columns = columns.iter().map(|name| identifier(name)).collect::<Result<Vec<_>, _>>()?;
            statements.push(format!("CREATE INDEX ON {schema}.{table_name} ({});", columns.join(", ")));
        }
    }
    for change in &plan.changes {
        let (schema_name, table) = match change {
            Change::AddColumn { schema, table, .. } | Change::CreateIndex { schema, table, .. } => (schema,table),
        };
        if schema_name.starts_with("pg_") || schema_name == "information_schema" { return Err("System schemas are never writable".into()); }
        if !catalog.columns.iter().any(|c| &c.schema == schema_name && &c.table == table) { return Err("Edit target must be an inspected ordinary table".into()); }
        let relation = format!("{}.{}", identifier(schema_name)?, identifier(table)?);
        match change {
            Change::AddColumn { column, .. } => {
                if !column.nullable || column.default.is_some() || column.primary_key || column.unique || column.reference.is_some() {
                    return Err("Existing tables accept only nullable columns without defaults/constraints; destructive changes and backfills are not supported".into());
                }
                if catalog.columns.iter().any(|c| &c.schema == schema_name && &c.table == table && c.column == column.name) { return Err("Column already exists".into()); }
                statements.push(format!("ALTER TABLE {relation} ADD COLUMN {} {};", identifier(&column.name)?, column.kind.sql()));
            }
            Change::CreateIndex { columns, .. } => {
                if columns.is_empty() || columns.len() > 4 || columns.iter().any(|name| !catalog.columns.iter().any(|c| &c.schema == schema_name && &c.table == table && &c.column == name)) { return Err("Index requires 1–4 inspected columns".into()); }
                let columns = columns.iter().map(|c| identifier(c)).collect::<Result<Vec<_>,_>>()?;
                statements.push(format!("CREATE INDEX ON {relation} ({});", columns.join(", ")));
            }
        }
    }
    Ok(statements)
}

pub const SETTINGS: &[&str] = &[
    "SET LOCAL statement_timeout = '15s';",
    "SET LOCAL lock_timeout = '2s';",
    "SET LOCAL search_path = pg_catalog;",
];
pub fn script(statements: &[String]) -> String {
    format!("BEGIN;\n{}\n\n{}\n\nCOMMIT;", SETTINGS.join("\n"), statements.join("\n\n"))
}

pub const FORMAT: &str = r#"Return ONLY a JSON object with this shape (no SQL, no Markdown):
{"summary":"what this schema supports","assumptions":["explicit assumptions and limitations"],"tables":[{"name":"projects","columns":[{"name":"id","kind":"uuid","primary_key":true,"default":"uuid"},{"name":"name","kind":"text"},{"name":"created_at","kind":"timestamp","default":"now"}],"indexes":[["name"]]}]}
Allowed kinds: uuid,text,integer,bigint,boolean,numeric,timestamp,jsonb. Allowed defaults: uuid,now,true,false (strings), or null. Columns may have nullable,primary_key,unique booleans and reference:{"table":"other_table","column":"id"}. Every table needs exactly one primary key. Lowercase identifiers 1–48 ASCII characters. Max 12 tables, 24 columns per table, 6 indexes per table. References must target a compatible unique column within this plan. No SQL text, arbitrary expressions, extensions, roles, seed data, functions or policies. Foreign key indexes are added by the compiler. For new tables choose target_schema from the inspected schemas (e.g. public) or omit it to use a fresh isolated namespace. To edit existing tables instead, tables may be [] and changes may contain up to 12 entries: {"operation":"add_column","schema":"public","table":"projects","column":{"name":"description","kind":"text","nullable":true}} or {"operation":"create_index","schema":"public","table":"projects","columns":["name"]}. Existing-table column additions MUST be nullable, without defaults, keys, uniqueness or references. Only inspected ordinary tables/columns are valid targets. No drops, renames, type changes, data writes or arbitrary SQL. Optional reply is a conversational explanation. If requirements are unclear or the user asks a question, return ONLY {"reply":"your helpful conversational answer or clarifying question"} with NO schema fields; ask follow-ups instead of guessing. Do not claim end-to-end production readiness: application roles, RLS policies where appropriate, backups/PITR, migrations and load testing need separate review."#;

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Plan { serde_json::from_str(r#"{"summary":"projects","tables":[{"name":"projects","columns":[{"name":"id","kind":"uuid","primary_key":true,"default":"uuid"}]}]}"#).unwrap() }
    #[test]
    fn ddl_is_additive_namespaced_and_cannot_be_model_sql() {
        let plan = sample();
        let sql = script(&compile(&plan, "mosh_test").unwrap());
        assert!(sql.contains("CREATE SCHEMA \"mosh_test\";"));
        assert!(sql.contains("PRIMARY KEY"));
        assert!(sql.starts_with("BEGIN;"));
        assert!(sql.ends_with("COMMIT;"));
        let mut invalid = sample(); invalid.tables[0].name = "x; DROP SCHEMA public CASCADE".into();
        assert!(compile(&invalid, "mosh_test").is_err());
        assert!(compile(&plan, "public").is_err());
        assert!(serde_json::from_str::<Plan>(r#"{"summary":"bad","tables":[],"sql":"DROP TABLE x"}"#).is_err());
    }
    #[test]
    fn constraints_and_reference_boundaries_are_checked() {
        let mut plan = sample();
        plan.tables[0].columns[0].reference = Some(Reference { table: "external".into(), column: "id".into() });
        assert!(compile(&plan, "mosh_test").is_err());
        let mut plan = sample(); plan.tables[0].columns[0].nullable = true;
        assert!(compile(&plan, "mosh_test").is_err());
        let mut plan = sample(); plan.tables[0].columns[0].kind = Kind::Text;
        assert!(compile(&plan, "mosh_test").is_err());
        let mut plan = sample(); plan.tables[0].indexes.push(vec!["missing".into()]);
        assert!(compile(&plan, "mosh_test").is_err());
    }
    #[test]
    fn existing_table_edits_are_additive_and_catalog_scoped() {
        let catalog=Catalog { schemas:vec!["public".into()],columns:vec![ExistingColumn {schema:"public".into(),table:"projects".into(),column:"id".into(),kind:"uuid".into(),nullable:false,default_value:String::new()}],..Catalog::default() };
        let raw=r#"{"summary":"Add optional notes", "tables":[],"changes":[{"operation":"add_column","schema":"public","table":"projects","column":{"name":"notes","kind":"text","nullable":true}}]}"#;
        let plan:Plan=serde_json::from_str(raw).unwrap();
        let sql=script(&compile_with_catalog(&plan,"mosh_test",&catalog).unwrap());
        assert!(sql.contains("ALTER TABLE \"public\".\"projects\" ADD COLUMN \"notes\" text;"));
        assert!(!sql.contains("CREATE SCHEMA"));
        for invalid in [raw.replace("\"nullable\":true","\"nullable\":false"),raw.replace("\"notes\"","\"id\""),raw.replace("\"public\"","\"pg_catalog\""),raw.replace("\"projects\"","\"unknown\"")] {
            let plan:Plan=serde_json::from_str(&invalid).unwrap(); assert!(compile_with_catalog(&plan,"mosh_test",&catalog).is_err());
        }
        assert!(serde_json::from_str::<Plan>(r#"{"summary":"drop", "changes":[{"operation":"drop_table","schema":"public","table":"projects"}]}"#).is_err());
        assert!(serde_json::from_str::<Plan>(r#"{"summary":"raw", "sql":"DELETE FROM projects"}"#).is_err());
        let mut plan=sample();plan.target_schema=Some("public".into());plan.tables[0].name="tasks".into();
        let sql=script(&compile_with_catalog(&plan,"mosh_test",&catalog).unwrap());
        assert!(sql.contains("CREATE TABLE \"public\".\"tasks\""));assert!(!sql.contains("CREATE SCHEMA"));
    }

}
