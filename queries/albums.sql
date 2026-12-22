--: Album()

--! insert : Album
INSERT INTO albums(instance_id, immich_id, name)
VALUES(:instance_id, :immich_id, :name) RETURNING *;

--! get : Album
SELECT * FROM albums;

--! where_id : Album
SELECT * FROM albums WHERE id = :id;