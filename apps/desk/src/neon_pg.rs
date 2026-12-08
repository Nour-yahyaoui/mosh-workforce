//! The local PostgreSQL inspection tool. No model-provided query is executed.
use sqlx::{Executor, PgPool, Row};
use crate::neon_schema::{Catalog, ExistingColumn, identifier};

pub async fn inspect(pool: &PgPool) -> Result<(String, Catalog), String> {
    let work = async {
        let mut tx = pool.begin().await?;
        tx.execute("SET TRANSACTION READ ONLY").await?;
        tx.execute("SET LOCAL statement_timeout = '5s'").await?;
        let database: String = sqlx::query_scalar("SELECT current_database()").fetch_one(&mut *tx).await?;
        let schemas: Vec<String> = sqlx::query_scalar("SELECT nspname::text FROM pg_catalog.pg_namespace WHERE left(nspname,3) <> 'pg_' AND nspname <> 'information_schema' AND has_schema_privilege(oid,'USAGE') ORDER BY nspname LIMIT 129").fetch_all(&mut *tx).await?;
        let rows = sqlx::query("SELECT i.table_schema::text,i.table_name::text,i.column_name::text,i.data_type::text,i.is_nullable::text,COALESCE(i.column_default,'')::text FROM information_schema.columns i JOIN pg_catalog.pg_namespace n ON n.nspname=i.table_schema JOIN pg_catalog.pg_class c ON c.relnamespace=n.oid AND c.relname=i.table_name WHERE left(i.table_schema,3) <> 'pg_' AND i.table_schema <> 'information_schema' AND c.relkind='r' AND c.relpersistence='p' ORDER BY i.table_schema,i.table_name,i.ordinal_position LIMIT 1001").fetch_all(&mut *tx).await?;
        let columns = rows.iter().map(|r| ExistingColumn { schema:r.get(0),table:r.get(1),column:r.get(2),kind:r.get(3),nullable:r.get::<String,_>(4)=="YES",default_value:r.get(5) }).collect::<Vec<_>>();
        let constraints: Vec<String> = sqlx::query_scalar("SELECT n.nspname || '.' || c.relname || ':' || k.conname || ':' || pg_catalog.pg_get_constraintdef(k.oid) FROM pg_catalog.pg_constraint k JOIN pg_catalog.pg_class c ON c.oid=k.conrelid JOIN pg_catalog.pg_namespace n ON n.oid=c.relnamespace WHERE left(n.nspname,3) <> 'pg_' AND n.nspname <> 'information_schema' AND has_table_privilege(c.oid,'SELECT') ORDER BY n.nspname,c.relname,k.conname LIMIT 1001").fetch_all(&mut *tx).await?;
        let indexes: Vec<String> = sqlx::query_scalar("SELECT schemaname || '.' || tablename || ':' || indexdef FROM pg_catalog.pg_indexes WHERE left(schemaname,3) <> 'pg_' AND schemaname <> 'information_schema' ORDER BY schemaname,tablename,indexname LIMIT 1001").fetch_all(&mut *tx).await?;
        tx.rollback().await?;
        Ok::<_,sqlx::Error>((database,Catalog {schemas,columns,constraints,indexes}))
    };
    let (database,catalog) = tokio::time::timeout(std::time::Duration::from_secs(10),work).await.map_err(|_| "Schema inspection timed out")?.map_err(|_| "Could not inspect schema with the current role")?;
    if catalog.schemas.len()>128 || catalog.columns.len()>1000 || catalog.constraints.len()>1000 || catalog.indexes.len()>1000 || serde_json::to_string(&catalog).unwrap_or_default().len()>200000 {
        return Err("Database catalog exceeds the bounded inspection limit; use a narrower-privilege role or branch".into());
    }
    Ok((database,catalog))
}

pub async fn sample(pool: &PgPool, catalog: &Catalog, schema: &str, table: &str) -> Result<(String,Vec<String>),String> {
    let columns = catalog.columns.iter().filter(|c| c.schema==schema && c.table==table).map(|c| identifier(&c.column)).collect::<Result<Vec<_>,_>>()?;
    if columns.is_empty() { return Err("Choose an inspected ordinary table".into()); }
    let sql = format!("SELECT left(row_to_json(sample)::text, 2000) FROM (SELECT {} FROM {}.{} LIMIT 5) AS sample;",columns.join(", "),identifier(schema)?,identifier(table)?);
    let work = async {
        let mut tx=pool.begin().await?;
        tx.execute("SET TRANSACTION READ ONLY").await?;
        tx.execute("SET LOCAL statement_timeout = '5s'").await?;
        tx.execute("SET LOCAL search_path = pg_catalog").await?;
        let rows: Vec<String> = sqlx::query_scalar(&sql).fetch_all(&mut *tx).await?;
        tx.rollback().await?;
        Ok::<_,sqlx::Error>(rows)
    };
    let rows=tokio::time::timeout(std::time::Duration::from_secs(10),work).await.map_err(|_| "Row preview timed out")?.map_err(|_| "Could not read the selected table; check role privileges/RLS")?;
    Ok((sql,rows))
}
