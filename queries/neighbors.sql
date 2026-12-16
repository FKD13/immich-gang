--: Neighbor(alias?)

--! insert (alias?) : Neighbor
INSERT INTO neighbors(url, alias) VALUES(:url, :alias) RETURNING *;

--! get_all : Neighbor
SELECT * FROM neighbors;

--! find : Neighbor
SELECT * FROM neighbors WHERE id = :id;
