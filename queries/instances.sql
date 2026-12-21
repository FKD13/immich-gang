--: Instance()

--! insert : Instance
INSERT INTO instances(url, api_key) VALUES (:url, :api_key) RETURNING *;

--! get_all : Instance
SELECT * FROM instances;

--! get_by_id : Instance
SELECT * FROM instances WHERE id = :id;

--! where(id?, url?, api_key?) : Instance
SELECT * FROM instances WHERE
    (id = :id OR :id IS NULL) and
    (url = :url OR :url IS NULL) and
    (api_key = :api_key OR :api_key IS NULL);
