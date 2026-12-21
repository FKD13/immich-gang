--: Neighbor(alias?)

--! insert (alias?) : Neighbor
INSERT INTO neighbors(url, alias) VALUES(:url, :alias) RETURNING *;

--! get_all : Neighbor
SELECT * FROM neighbors;

--! get_by_id : Neighbor
SELECT * FROM neighbors WHERE id = :id;

--! where(id?, url?, alias?) : Neighbor
SELECT * FROM neighbors WHERE
    (id = :id OR :id IS NULL) and
    (url = :url OR :url IS NULL) and
    (alias = :alias OR :alias IS NULL);
