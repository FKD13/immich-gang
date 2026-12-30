use std::collections::{HashMap, HashSet};

use anyhow::Result;
use cornucopia::queries::assets::Asset;
use serde::{Deserialize, Serialize};
use tokio::task::JoinSet;
use tracing::warn;
use uuid::Uuid;

use crate::AppState;

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ImmichAlbum {
    pub id: Uuid,
    pub album_name: String,
    pub album_thumbnail_asset_id: Option<Uuid>,
}

pub async fn sync_albums(state: AppState) -> Result<()> {
    let client = reqwest::Client::new();

    let albums: Vec<ImmichAlbum> = client
        .get(format!("{}api/albums", state.instance.url))
        .query(&[("apiKey", &state.instance.api_key)])
        .send()
        .await?
        .json()
        .await?;

    let mut join_set = JoinSet::new();
    for album in albums {
        join_set.spawn(sync_album(state.clone(), album));
    }
    let res = join_set.join_all().await;
    for r in res {
        r?;
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ImmichTimeBucketSmall {
    pub time_bucket: String,
    pub count: i64,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ImmichTimeBucket {
    pub id: Vec<Uuid>,
}

async fn sync_album(state: AppState, album: ImmichAlbum) -> Result<()> {
    let opt_album = cornucopia::queries::albums::where_immich_id()
        .bind(state.client.as_ref(), &album.id)
        .opt()
        .await?;

    let assets_map: HashMap<Uuid, Asset> = cornucopia::queries::assets::where_instance_id()
        .bind(state.client.as_ref(), &state.instance.id)
        .all()
        .await?
        .into_iter()
        .map(|a| (a.immich_id, a))
        .collect();

    let album = match opt_album {
        Some(album) => album,
        None => {
            cornucopia::queries::albums::insert()
                .bind(
                    state.client.as_ref(),
                    &state.instance.id,
                    &album.id,
                    &album.album_name,
                    &match &album.album_thumbnail_asset_id {
                        Some(id) => Some(
                            cornucopia::queries::assets::where_immich_id()
                                .bind(state.client.as_ref(), id)
                                .one()
                                .await?
                                .id,
                        ),
                        None => None,
                    },
                )
                .one()
                .await?
        }
    };

    let client = reqwest::Client::new();

    let buckets: Vec<ImmichTimeBucketSmall> = client
        .get(format!("{}api/timeline/buckets", state.instance.url))
        .query(&[
            ("apiKey", &state.instance.api_key),
            ("albumId", &album.immich_id.into()),
        ])
        .send()
        .await?
        .json()
        .await?;

    for bucket in buckets {
        let bucket: ImmichTimeBucket = client
            .get(format!("{}api/timeline/bucket", state.instance.url))
            .query(&[
                ("apiKey", &state.instance.api_key),
                ("albumId", &album.immich_id.into()),
                ("timeBucket", &bucket.time_bucket),
            ])
            .send()
            .await?
            .json()
            .await?;

        for id in bucket.id {
            if let Some(asset) = assets_map.get(&id)
                && let Err(err) = cornucopia::queries::albums::link_asset()
                    .bind(state.client.as_ref(), &album.id, &asset.id)
                    .await
            {
                warn!("fail to link asset to album: {}", err)
            };
        }
    }

    Ok(())
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
struct ImmichAsset {
    pub id: Uuid,
    pub checksum: String,
}

pub async fn sync_assets(state: AppState) -> Result<()> {
    let client = reqwest::Client::new();

    let assets_set: HashSet<Uuid> = cornucopia::queries::assets::where_instance_id()
        .bind(state.client.as_ref(), &state.instance.id)
        .all()
        .await?
        .iter()
        .map(|a| a.immich_id)
        .collect();

    let buckets: Vec<ImmichTimeBucketSmall> = client
        .get(format!("{}api/timeline/buckets", state.instance.url))
        .query(&[("apiKey", &state.instance.api_key)])
        .send()
        .await?
        .json()
        .await?;

    for bucket in buckets {
        let bucket: ImmichTimeBucket = client
            .get(format!("{}api/timeline/bucket", state.instance.url))
            .query(&[
                ("apiKey", &state.instance.api_key),
                ("timeBucket", &bucket.time_bucket),
            ])
            .send()
            .await?
            .json()
            .await?;

        for id in bucket.id {
            // Skip API fetch if already fetched before.
            // TODO: be smarter about this, from time to time this should be refreshed.
            if assets_set.contains(&id) {
                continue;
            }

            let asset: ImmichAsset = client
                .get(format!("{}api/assets/{}", state.instance.url, id))
                .query(&[("apiKey", &state.instance.api_key)])
                .send()
                .await?
                .json()
                .await?;

            match cornucopia::queries::assets::insert()
                .bind(
                    state.client.as_ref(),
                    &state.instance.id,
                    &asset.id,
                    &asset.checksum,
                    &None,
                )
                .one()
                .await
            {
                Ok(_) => {}
                Err(err) => println!("failed to insert asset: {}", err),
            }
        }
    }

    Ok(())
}
