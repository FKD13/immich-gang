// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertParams<T1: crate::StringSql> {
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub name: T1,
    pub cover_id: Option<uuid::Uuid>,
}
#[derive(Clone, Copy, Debug)]
pub struct LinkAssetParams {
    pub album_id: uuid::Uuid,
    pub asset_id: uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Album {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub name: String,
    pub cover_id: Option<uuid::Uuid>,
}
pub struct AlbumBorrowed<'a> {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub name: &'a str,
    pub cover_id: Option<uuid::Uuid>,
}
impl<'a> From<AlbumBorrowed<'a>> for Album {
    fn from(
        AlbumBorrowed {
            id,
            instance_id,
            immich_id,
            name,
            cover_id,
        }: AlbumBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            instance_id,
            immich_id,
            name: name.into(),
            cover_id,
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub struct AlbumAssets {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub name: String,
    pub cover_id: Option<uuid::Uuid>,
    pub asset_ids: Option<Vec<uuid::Uuid>>,
}
pub struct AlbumAssetsBorrowed<'a> {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub name: &'a str,
    pub cover_id: Option<uuid::Uuid>,
    pub asset_ids: Option<crate::ArrayIterator<'a, uuid::Uuid>>,
}
impl<'a> From<AlbumAssetsBorrowed<'a>> for AlbumAssets {
    fn from(
        AlbumAssetsBorrowed {
            id,
            instance_id,
            immich_id,
            name,
            cover_id,
            asset_ids,
        }: AlbumAssetsBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            instance_id,
            immich_id,
            name: name.into(),
            cover_id,
            asset_ids: asset_ids.map(|v| v.map(|v| v).collect()),
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct AlbumQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<AlbumBorrowed, tokio_postgres::Error>,
    mapper: fn(AlbumBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> AlbumQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(AlbumBorrowed) -> R) -> AlbumQuery<'c, 'a, 's, C, R, N> {
        AlbumQuery {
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
pub struct AlbumAssetsQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<AlbumAssetsBorrowed, tokio_postgres::Error>,
    mapper: fn(AlbumAssetsBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> AlbumAssetsQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(
        self,
        mapper: fn(AlbumAssetsBorrowed) -> R,
    ) -> AlbumAssetsQuery<'c, 'a, 's, C, R, N> {
        AlbumAssetsQuery {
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
        "INSERT INTO albums(instance_id, immich_id, name, cover_id) VALUES($1, $2, $3, $4) RETURNING *",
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
    pub fn bind<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>(
        &'s self,
        client: &'c C,
        instance_id: &'a uuid::Uuid,
        immich_id: &'a uuid::Uuid,
        name: &'a T1,
        cover_id: &'a Option<uuid::Uuid>,
    ) -> AlbumQuery<'c, 'a, 's, C, Album, 4> {
        AlbumQuery {
            client,
            params: [instance_id, immich_id, name, cover_id],
            typed_params: Some([
                (instance_id, postgres_types::Type::UUID),
                (immich_id, postgres_types::Type::UUID),
                (name, postgres_types::Type::TEXT),
                (cover_id, postgres_types::Type::UUID),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AlbumBorrowed, tokio_postgres::Error> {
                Ok(AlbumBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    name: row.try_get(3)?,
                    cover_id: row.try_get(4)?,
                })
            },
            mapper: |it| Album::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertParams<T1>,
        AlbumQuery<'c, 'a, 's, C, Album, 4>,
        C,
    > for InsertStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertParams<T1>,
    ) -> AlbumQuery<'c, 'a, 's, C, Album, 4> {
        self.bind(
            client,
            &params.instance_id,
            &params.immich_id,
            &params.name,
            &params.cover_id,
        )
    }
}
pub struct GetStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get() -> GetStmt {
    GetStmt("SELECT * FROM albums", None)
}
impl GetStmt {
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
    ) -> AlbumQuery<'c, 'a, 's, C, Album, 0> {
        AlbumQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AlbumBorrowed, tokio_postgres::Error> {
                Ok(AlbumBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    name: row.try_get(3)?,
                    cover_id: row.try_get(4)?,
                })
            },
            mapper: |it| Album::from(it),
        }
    }
}
pub struct WhereIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_id() -> WhereIdStmt {
    WhereIdStmt("SELECT * FROM albums WHERE id = $1", None)
}
impl WhereIdStmt {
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
    ) -> AlbumQuery<'c, 'a, 's, C, Album, 1> {
        AlbumQuery {
            client,
            params: [id],
            typed_params: Some([(id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AlbumBorrowed, tokio_postgres::Error> {
                Ok(AlbumBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    name: row.try_get(3)?,
                    cover_id: row.try_get(4)?,
                })
            },
            mapper: |it| Album::from(it),
        }
    }
}
pub struct WhereImmichIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_immich_id() -> WhereImmichIdStmt {
    WhereImmichIdStmt("SELECT * FROM albums WHERE immich_id = $1", None)
}
impl WhereImmichIdStmt {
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
        immich_id: &'a uuid::Uuid,
    ) -> AlbumQuery<'c, 'a, 's, C, Album, 1> {
        AlbumQuery {
            client,
            params: [immich_id],
            typed_params: Some([(immich_id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AlbumBorrowed, tokio_postgres::Error> {
                Ok(AlbumBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    name: row.try_get(3)?,
                    cover_id: row.try_get(4)?,
                })
            },
            mapper: |it| Album::from(it),
        }
    }
}
pub struct LinkAssetStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn link_asset() -> LinkAssetStmt {
    LinkAssetStmt(
        "INSERT INTO album_assets(album_id, asset_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        None,
    )
}
impl LinkAssetStmt {
    pub async fn prepare<'a, C: GenericClient>(
        mut self,
        client: &'a C,
    ) -> Result<Self, tokio_postgres::Error> {
        self.1 = Some(client.prepare(self.0).await?);
        Ok(self)
    }
    pub async fn bind<'c, 'a, 's, C: GenericClient>(
        &'s self,
        client: &'c C,
        album_id: &'a uuid::Uuid,
        asset_id: &'a uuid::Uuid,
    ) -> Result<u64, tokio_postgres::Error> {
        let typed_params: Option<[(&(dyn postgres_types::ToSql + Sync), postgres_types::Type); 2]> =
            Some([
                (album_id, postgres_types::Type::UUID),
                (asset_id, postgres_types::Type::UUID),
            ]);
        crate::client::async_::execute(
            client,
            self.0,
            &[album_id, asset_id],
            typed_params.as_ref().map(|params| params.as_slice()),
            self.1.as_ref(),
        )
        .await
    }
}
impl<'a, C: GenericClient + Send + Sync>
    crate::client::async_::Params<
        'a,
        'a,
        'a,
        LinkAssetParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for LinkAssetStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a LinkAssetParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.album_id, &params.asset_id))
    }
}
pub struct WhereIdWithAssetsStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_id_with_assets() -> WhereIdWithAssetsStmt {
    WhereIdWithAssetsStmt(
        "SELECT albums.*, f.asset_ids FROM albums INNER JOIN ( SELECT id, array_agg(asset_id) FILTER (WHERE asset_id IS NOT NULL) AS asset_ids FROM albums LEFT JOIN album_assets ON album_id = id WHERE id = $1 GROUP BY id ) AS f ON f.id = albums.id",
        None,
    )
}
impl WhereIdWithAssetsStmt {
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
    ) -> AlbumAssetsQuery<'c, 'a, 's, C, AlbumAssets, 1> {
        AlbumAssetsQuery {
            client,
            params: [id],
            typed_params: Some([(id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor:
                |row: &tokio_postgres::Row| -> Result<AlbumAssetsBorrowed, tokio_postgres::Error> {
                    Ok(AlbumAssetsBorrowed {
                        id: row.try_get(0)?,
                        instance_id: row.try_get(1)?,
                        immich_id: row.try_get(2)?,
                        name: row.try_get(3)?,
                        cover_id: row.try_get(4)?,
                        asset_ids: row.try_get(5)?,
                    })
                },
            mapper: |it| AlbumAssets::from(it),
        }
    }
}
