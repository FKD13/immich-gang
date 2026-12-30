// This file was generated with `cornucopia`. Do not modify.

#[derive(Debug)]
pub struct InsertParams<T1: crate::StringSql> {
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub checksum: T1,
    pub shared_link_id: Option<uuid::Uuid>,
}
#[derive(Clone, Copy, Debug)]
pub struct LinkAlbumParams {
    pub album_id: uuid::Uuid,
    pub asset_id: uuid::Uuid,
}
#[derive(Clone, Copy, Debug)]
pub struct UpdateParams {
    pub immich_id: uuid::Uuid,
    pub shared_link_id: uuid::Uuid,
    pub id: uuid::Uuid,
}
#[derive(Debug, Clone, PartialEq)]
pub struct Asset {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub checksum: String,
    pub shared_link_id: Option<uuid::Uuid>,
}
pub struct AssetBorrowed<'a> {
    pub id: uuid::Uuid,
    pub instance_id: uuid::Uuid,
    pub immich_id: uuid::Uuid,
    pub checksum: &'a str,
    pub shared_link_id: Option<uuid::Uuid>,
}
impl<'a> From<AssetBorrowed<'a>> for Asset {
    fn from(
        AssetBorrowed {
            id,
            instance_id,
            immich_id,
            checksum,
            shared_link_id,
        }: AssetBorrowed<'a>,
    ) -> Self {
        Self {
            id,
            instance_id,
            immich_id,
            checksum: checksum.into(),
            shared_link_id,
        }
    }
}
use crate::client::async_::GenericClient;
use futures::{self, StreamExt, TryStreamExt};
pub struct AssetQuery<'c, 'a, 's, C: GenericClient, T, const N: usize> {
    client: &'c C,
    params: [&'a (dyn postgres_types::ToSql + Sync); N],
    typed_params: Option<[(&'a (dyn postgres_types::ToSql + Sync), postgres_types::Type); N]>,
    query: &'static str,
    cached: Option<&'s tokio_postgres::Statement>,
    extractor: fn(&tokio_postgres::Row) -> Result<AssetBorrowed, tokio_postgres::Error>,
    mapper: fn(AssetBorrowed) -> T,
}
impl<'c, 'a, 's, C, T: 'c, const N: usize> AssetQuery<'c, 'a, 's, C, T, N>
where
    C: GenericClient,
{
    pub fn map<R>(self, mapper: fn(AssetBorrowed) -> R) -> AssetQuery<'c, 'a, 's, C, R, N> {
        AssetQuery {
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
        "INSERT INTO assets(instance_id,  immich_id, checksum, shared_link_id) VALUES($1, $2, $3, $4) RETURNING *",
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
        checksum: &'a T1,
        shared_link_id: &'a Option<uuid::Uuid>,
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 4> {
        AssetQuery {
            client,
            params: [instance_id, immich_id, checksum, shared_link_id],
            typed_params: Some([
                (instance_id, postgres_types::Type::UUID),
                (immich_id, postgres_types::Type::UUID),
                (checksum, postgres_types::Type::TEXT),
                (shared_link_id, postgres_types::Type::UUID),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient, T1: crate::StringSql>
    crate::client::async_::Params<
        'c,
        'a,
        's,
        InsertParams<T1>,
        AssetQuery<'c, 'a, 's, C, Asset, 4>,
        C,
    > for InsertStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a InsertParams<T1>,
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 4> {
        self.bind(
            client,
            &params.instance_id,
            &params.immich_id,
            &params.checksum,
            &params.shared_link_id,
        )
    }
}
pub struct GetStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn get() -> GetStmt {
    GetStmt("SELECT * FROM assets", None)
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
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 0> {
        AssetQuery {
            client,
            params: [],
            typed_params: Some([]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
pub struct WhereIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_id() -> WhereIdStmt {
    WhereIdStmt("SELECT * FROM assets WHERE id = $1", None)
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
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 1> {
        AssetQuery {
            client,
            params: [id],
            typed_params: Some([(id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
pub struct WhereInstanceIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_instance_id() -> WhereInstanceIdStmt {
    WhereInstanceIdStmt("SELECT * FROM assets WHERE instance_id = $1", None)
}
impl WhereInstanceIdStmt {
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
        instance_id: &'a uuid::Uuid,
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 1> {
        AssetQuery {
            client,
            params: [instance_id],
            typed_params: Some([(instance_id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
pub struct WhereImmichIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_immich_id() -> WhereImmichIdStmt {
    WhereImmichIdStmt("SELECT * FROM assets WHERE immich_id = $1", None)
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
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 1> {
        AssetQuery {
            client,
            params: [immich_id],
            typed_params: Some([(immich_id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
pub struct WhereAlbumIdStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn where_album_id() -> WhereAlbumIdStmt {
    WhereAlbumIdStmt(
        "SELECT assets.* FROM assets INNER JOIN album_assets ON assets.id = album_assets.asset_id WHERE album_id = $1",
        None,
    )
}
impl WhereAlbumIdStmt {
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
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 1> {
        AssetQuery {
            client,
            params: [album_id],
            typed_params: Some([(album_id, postgres_types::Type::UUID)]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
pub struct LinkAlbumStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn link_album() -> LinkAlbumStmt {
    LinkAlbumStmt(
        "INSERT INTO album_assets(album_id, asset_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        None,
    )
}
impl LinkAlbumStmt {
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
        LinkAlbumParams,
        std::pin::Pin<
            Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
        >,
        C,
    > for LinkAlbumStmt
{
    fn params(
        &'a self,
        client: &'a C,
        params: &'a LinkAlbumParams,
    ) -> std::pin::Pin<
        Box<dyn futures::Future<Output = Result<u64, tokio_postgres::Error>> + Send + 'a>,
    > {
        Box::pin(self.bind(client, &params.album_id, &params.asset_id))
    }
}
pub struct UpdateStmt(&'static str, Option<tokio_postgres::Statement>);
pub fn update() -> UpdateStmt {
    UpdateStmt(
        "UPDATE assets SET immich_id = $1, shared_link_id = $2 WHERE id = $3 RETURNING *",
        None,
    )
}
impl UpdateStmt {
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
        shared_link_id: &'a uuid::Uuid,
        id: &'a uuid::Uuid,
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 3> {
        AssetQuery {
            client,
            params: [immich_id, shared_link_id, id],
            typed_params: Some([
                (immich_id, postgres_types::Type::UUID),
                (shared_link_id, postgres_types::Type::UUID),
                (id, postgres_types::Type::UUID),
            ]),
            query: self.0,
            cached: self.1.as_ref(),
            extractor: |row: &tokio_postgres::Row| -> Result<AssetBorrowed, tokio_postgres::Error> {
                Ok(AssetBorrowed {
                    id: row.try_get(0)?,
                    instance_id: row.try_get(1)?,
                    immich_id: row.try_get(2)?,
                    checksum: row.try_get(3)?,
                    shared_link_id: row.try_get(4)?,
                })
            },
            mapper: |it| Asset::from(it),
        }
    }
}
impl<'c, 'a, 's, C: GenericClient>
    crate::client::async_::Params<'c, 'a, 's, UpdateParams, AssetQuery<'c, 'a, 's, C, Asset, 3>, C>
    for UpdateStmt
{
    fn params(
        &'s self,
        client: &'c C,
        params: &'a UpdateParams,
    ) -> AssetQuery<'c, 'a, 's, C, Asset, 3> {
        self.bind(
            client,
            &params.immich_id,
            &params.shared_link_id,
            &params.id,
        )
    }
}
