// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub url: T1,
    pub api_key: T2,
}
#[derive(Debug)]
pub struct WhereParams<T1: crate::StringSql, T2: crate::StringSql> {
    pub id: Option<uuid::Uuid>,
    pub url: Option<T1>,
    pub api_key: Option<T2>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Instance {
    pub id: uuid::Uuid,
    pub url: String,
    pub api_key: String,
}
pub struct InstanceBorrowed<'a> {
    pub id: uuid::Uuid,
    pub url: &'a str,
    pub api_key: &'a str,
}
impl<'a> From<InstanceBorrowed<'a>> for Instance {
    fn from(InstanceBorrowed { id, url, api_key }: InstanceBorrowed<'a>) -> Self {
        Self {
            id,
            url: url.into(),
            api_key: api_key.into(),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct InstanceQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<InstanceBorrowed, tokio_postgres::Error>,
    mapper: fn(InstanceBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> InstanceQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(InstanceBorrowed) -> R) -> InstanceQuery<'c, 'a, 's, C, R, N> {
        InstanceQuery {
            client: self.client,
            params: self.params,
            typed_params: self.typed_params,
            query: self.query,
            cached: self.cached,
            extractor: self.extractor,
            mapper,
        }
    }
    pub async fn one(self) -> Result<T, tokio_postgres::Error> {
        let row = crate::client::async_::one(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok((self.mapper)((self.extractor)(&row)?))
    }
    pub async fn all(self) -> Result<Vec<T>, tokio_postgres::Error> {
        self.iter().await?.try_collect().await
    }
    pub async fn opt(self) -> Result<Option<T>, tokio_postgres::Error> {
        let opt_row = crate::client::async_::opt(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        Ok(opt_row
            .map(|row| {
                let extracted = (self.extractor)(&row)?;
                Ok((self.mapper)(extracted))
            })
            .transpose()?)
    }
    pub async fn iter(
        self,
    ) -> Result<
        impl futures::Stream<Item = Result<T, tokio_postgres::Error>> + 'c,
        tokio_postgres::Error,
    > {
        let stream = crate::client::async_::raw(
            self.client,
            self.query,
            &self.params,
            self.typed_params.as_ref().map(|p| p.as_slice()),
            self.cached,
        )
        .await?;
        let mapped = stream
            .map(move |res| {
                res.and_then(|row| {
                    let extracted = (self.extractor)(&row)?;
                    Ok((self.mapper)(extracted))
                })
            })
            .into_stream();
        Ok(mapped)
    }
}
pub struct InsertStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn insert() -> InsertStmt {
    InsertStmt(
        "INSERT INTO instances(url, api_key) VALUES ($1, $2) RETURNING *",
        None,
    )
}
impl InsertStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        url: &'a T1,
        api_key: &'a T2,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 2> {
        InstanceQuery {
            client,
            params: [url, api_key],
            typed_params: Some([
                (url, postgres_types::Type::TEXT),
                (api_key, postgres_types::Type::TEXT),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<InstanceBorrowed, tokio_postgres::Error> {
                    Ok(InstanceBorrowed {
                        id: row.try_get(0)?,
                        url: row.try_get(1)?,
                        api_key: row.try_get(2)?,
                    })
                },
            mapper: |it| Instance::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertParams<T1, T2>,
        InstanceQuery<'c, 'a, 's, C, Instance, 2>,
        C,
    > for InsertStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertParams<T1, T2>,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 2> {
        self.bind(client, &params.url, &params.api_key)
    }
}
pub struct GetAllStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_all() -> GetAllStmt {
    GetAllStmt("SELECT * FROM instances", None)
}
impl GetAllStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 0> {
        InstanceQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<InstanceBorrowed, tokio_postgres::Error> {
                    Ok(InstanceBorrowed {
                        id: row.try_get(0)?,
                        url: row.try_get(1)?,
                        api_key: row.try_get(2)?,
                    })
                },
            mapper: |it| Instance::from(it),
        }
    }
}
pub struct GetByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_by_id() -> GetByIdStmt {
    GetByIdStmt("SELECT * FROM instances WHERE id = $1", None)
}
impl GetByIdStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a uuid::Uuid,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 1> {
        InstanceQuery {
            client,
            params: [id],
            typed_params: Some([(id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<InstanceBorrowed, tokio_postgres::Error> {
                    Ok(InstanceBorrowed {
                        id: row.try_get(0)?,
                        url: row.try_get(1)?,
                        api_key: row.try_get(2)?,
                    })
                },
            mapper: |it| Instance::from(it),
        }
    }
}
pub struct RWhereStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn r#where() -> RWhereStmt {
    RWhereStmt(
        "SELECT * FROM instances WHERE (id = $1 OR $1 IS NULL) and (url = $2 OR $2 IS NULL) and (api_key = $3 OR $3 IS NULL)",
        None,
    )
}
impl RWhereStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>(
        &'s self,
        client: &'c C,
        id: &'a Option<uuid::Uuid>,
        url: &'a Option<T1>,
        api_key: &'a Option<T2>,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 3> {
        InstanceQuery {
            client,
            params: [id, url, api_key],
            typed_params: Some([
                (id, postgres_types::Type::UUID),
                (url, postgres_types::Type::TEXT),
                (api_key, postgres_types::Type::TEXT),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<InstanceBorrowed, tokio_postgres::Error> {
                    Ok(InstanceBorrowed {
                        id: row.try_get(0)?,
                        url: row.try_get(1)?,
                        api_key: row.try_get(2)?,
                    })
                },
            mapper: |it| Instance::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql, T2: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        WhereParams<T1, T2>,
        InstanceQuery<'c, 'a, 's, C, Instance, 3>,
        C,
    > for RWhereStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a WhereParams<T1, T2>,
    ) -> InstanceQuery<'c, 'a, 's, C, Instance, 3> {
        self.bind(client, &params.id, &params.url, &params.api_key)
    }
}
