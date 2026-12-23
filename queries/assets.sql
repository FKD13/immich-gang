--: Asset(shared_link_id?)

--! insert (shared_link_id?) : Asset
INSERT INTO assets(instance_id,  immich_id, checksum, shared_link_id)
VALUES(:instance_id, :immich_id, :checksum, :shared_link_id) RETURNING *;

--! get : Asset
SELECT * FROM assets;

--! where_id : Asset
SELECT * FROM assets WHERE id = :id;

--! where_instance_id: Asset
SELECT * FROM assets WHERE instance_id = :instance_id;

--! where_immich_id : Asset
SELECT * FROM assets WHERE immich_id = :immich_id;

--! where_album_id : Asset
SELECT assets.* FROM assets INNER JOIN album_assets ON assets.id = album_assets.asset_id WHERE album_id = :album_id;

--! link_album
INSERT INTO album_assets(album_id, asset_id) VALUES (:album_id, :asset_id) ON CONFLICT DO NOTHING;

--! update : Asset
UPDATE assets SET immich_id = :immich_id, shared_link_id = :shared_link_id WHERE id = :id RETURNING *;