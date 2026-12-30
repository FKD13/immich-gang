--: Album(cover_id?)
--: AlbumAssets(cover_id?,asset_ids?)

--! insert(cover_id?) : Album
INSERT INTO albums(instance_id, immich_id, name, cover_id)
VALUES(:instance_id, :immich_id, :name, :cover_id) RETURNING *;

--! get : Album
SELECT * FROM albums;

--! where_id : Album
SELECT * FROM albums WHERE id = :id;

--! where_immich_id : Album
SELECT * FROM albums WHERE immich_id = :immich_id;

--! link_asset
INSERT INTO album_assets(album_id, asset_id) VALUES (:album_id, :asset_id) ON CONFLICT DO NOTHING;

--! where_id_with_assets : AlbumAssets
SELECT albums.*, f.asset_ids FROM albums INNER JOIN
(
    SELECT id, array_agg(asset_id) FILTER (WHERE asset_id IS NOT NULL) AS asset_ids
    FROM albums LEFT JOIN album_assets ON album_id = id
    WHERE id = :id GROUP BY id
)
AS f ON f.id = albums.id;
