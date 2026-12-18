--: Neighbor(alias?)

--! insert (alias?) : Neighbor
INSERT INTO neighbors(url, alias) VALUES(:url, :alias) RETURNING *;

--! get_all : Neighbor
SELECT * FROM neighbors;

--! get_by_id : Neighbor
SELECT * FROM neighbors WHERE id = :id;
