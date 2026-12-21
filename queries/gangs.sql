--: Gang()

--! insert (default_share?) : Gang
INSERT INTO gangs(album_id, default_share) VALUES(:album_id, :default_share) RETURNING *;

--! get_all : Gang
SELECT * FROM gangs;

--! get_by_id : Gang
SELECT * FROM gangs WHERE id = :id;

--! where(id?, album_id?, default_share?) : Gang
SELECT * FROM gangs WHERE
    (id = :id OR :id IS NULL) and
    (album_id = :album_id OR :album_id IS NULL) and
    (default_share = :default_share OR :default_share IS NULL);
