// This file was generated with `cornucopia`. Do not modify.

#[derive(Clone, Copy, Debug)]
pub struct InsertParams {
    pub album_id: uuid::Uuid,
    pub default_share: Option<bool>,
}
#[derive(Clone, Copy, Debug)]
pub struct WhereParams {
    pub id: Option<uuid::Uuid>,
    pub album_id: Option<uuid::Uuid>,
    pub default_share: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Copy)]
pub struct Gang {
    pub id: uuid::Uuid,
    pub album_id: uuid::Uuid,
    pub default_share: bool,
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct GangQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<Gang, tokio_postgres::Error>,
    mapper: fn(Gang) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> GangQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(Gang) -> R) -> GangQuery<'c, 'a, 's, C, R, N> {
        GangQuery {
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
        "INSERT INTO gangs(album_id, default_share) VALUES($1, $2) RETURNING *",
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
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        album_id: &'a uuid::Uuid,
        default_share: &'a Option<bool>,
    ) -> GangQuery<'c, 'a, 's, C, Gang, 2> {
        GangQuery {
            client,
            params: [album_id, default_share],
            typed_params: Some([
                (album_id, postgres_types::Type::UUID),
                (default_share, postgres_types::Type::BOOL),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<Gang, tokio_postgres::Error> {
                Ok(Gang {
                    id: row.try_get(0)?,
                    album_id: row.try_get(1)?,
                    default_share: row.try_get(2)?,
                })
            },
            mapper: |it| Gang::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, InsertParams, GangQuery<'c, 'a, 's, C, Gang, 2>, C>
    for InsertStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertParams,
    ) -> GangQuery<'c, 'a, 's, C, Gang, 2> {
        self.bind(client, &params.album_id, &params.default_share)
    }
}
pub struct GetAllStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_all() -> GetAllStmt {
    GetAllStmt("SELECT * FROM gangs", None)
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
    ) -> GangQuery<'c, 'a, 's, C, Gang, 0> {
        GangQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<Gang, tokio_postgres::Error> {
                Ok(Gang {
                    id: row.try_get(0)?,
                    album_id: row.try_get(1)?,
                    default_share: row.try_get(2)?,
                })
            },
            mapper: |it| Gang::from(it),
        }
    }
}
pub struct GetByIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get_by_id() -> GetByIdStmt {
    GetByIdStmt("SELECT * FROM gangs WHERE id = $1", None)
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
    ) -> GangQuery<'c, 'a, 's, C, Gang, 1> {
        GangQuery {
            client,
            params: [id],
            typed_params: Some([(id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<Gang, tokio_postgres::Error> {
                Ok(Gang {
                    id: row.try_get(0)?,
                    album_id: row.try_get(1)?,
                    default_share: row.try_get(2)?,
                })
            },
            mapper: |it| Gang::from(it),
        }
    }
}
pub struct RWhereStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn r#where() -> RWhereStmt {
    RWhereStmt(
        "SELECT * FROM gangs WHERE (id = $1 OR $1 IS NULL) and (album_id = $2 OR $2 IS NULL) and (default_share = $3 OR $3 IS NULL)",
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
    pub fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        id: &'a Option<uuid::Uuid>,
        album_id: &'a Option<uuid::Uuid>,
        default_share: &'a Option<bool>,
    ) -> GangQuery<'c, 'a, 's, C, Gang, 3> {
        GangQuery {
            client,
            params: [id, album_id, default_share],
            typed_params: Some([
                (id, postgres_types::Type::UUID),
                (album_id, postgres_types::Type::UUID),
                (default_share, postgres_types::Type::BOOL),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<Gang, tokio_postgres::Error> {
                Ok(Gang {
                    id: row.try_get(0)?,
                    album_id: row.try_get(1)?,
                    default_share: row.try_get(2)?,
                })
            },
            mapper: |it| Gang::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, WhereParams, GangQuery<'c, 'a, 's, C, Gang, 3>, C>
    for RWhereStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a WhereParams,
    ) -> GangQuery<'c, 'a, 's, C, Gang, 3> {
        self.bind(client, &params.id, &params.album_id, &params.default_share)
    }
}
