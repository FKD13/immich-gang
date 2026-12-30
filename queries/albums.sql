--: Album(cover_id?)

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