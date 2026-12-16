--! insert
INSERT INTO neighbors(url, alias) VALUES(:url, :alias);

--! get_all
SELECT * FROM neighbors;

--! find
SELECT * FROM neighbors WHERE id = :id;
