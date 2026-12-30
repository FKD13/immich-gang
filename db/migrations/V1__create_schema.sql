CREATE TABLE instances(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    url TEXT NOT NULL,
    api_key TEXT NOT NULL,
    UNIQUE (url, api_key)
);

CREATE TABLE albums(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    instance_id UUID REFERENCES instances(id) ON DELETE CASCADE NOT NULL,
    immich_id UUID NOT NULL UNIQUE,
    name text NOT NULL
);

CREATE TABLE shared_links(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    album_id UUID REFERENCES albums(id) ON DELETE CASCADE,
    url TEXT NOT NULL,
    key TEXT NOT NULL,
    UNIQUE (album_id, url, key)
);

CREATE TABLE assets(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    instance_id UUID REFERENCES instances(id) ON DELETE CASCADE NOT NULL,
    immich_id UUID NOT NULL UNIQUE,
    checksum TEXT NOT NULL UNIQUE,
    -- In case the asset is a remote asset (from a shared link) reference which here.
    -- immich_id will hold the id of the asset on the remote server.
    shared_link_id UUID REFERENCES shared_links(id)
);

-- Add cover asset id later to avoid circular dependency
ALTER TABLE albums ADD cover_id UUID REFERENCES assets(id) ON DELETE CASCADE;

CREATE TABLE album_assets(
    album_id UUID REFERENCES albums(id) ON DELETE CASCADE NOT NULL,
    asset_id UUID REFERENCES assets(id) ON DELETE CASCADE NOT NULL,
    PRIMARY KEY (album_id, asset_id)
);

CREATE TABLE neighbors(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    url TEXT UNIQUE NOT NULL,
    alias TEXT
);

-- A sharing "unit"
CREATE TABLE gangs(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    album_id UUID REFERENCES albums(id) ON DELETE CASCADE,
    -- The default share policy inside the sharing "unit"
    default_share boolean NOT NULL DEFAULT FALSE
);

-- Map which neighbors are part of a particular share "unit"
CREATE TABLE gang_memberships(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    gang_id UUID REFERENCES gangs(id) ON DELETE CASCADE NOT NULL ,
    neighbor_id UUID REFERENCES neighbors(id) ON DELETE CASCADE NOT NULL,
    -- Will the neighbor be able to see your linked album & assets, should be initialized with the "default_share" value
    share boolean NOT NULL,
    UNIQUE (gang_id, neighbor_id)
);

-- A remote asset present on a neighbor, within a particular share "unit"
CREATE TABLE gang_assets(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    gang_memberships_id UUID REFERENCES gang_memberships(id) ON DELETE CASCADE NOT NULL ,
    asset_id UUID NOT NULL,
    checksum TEXT NOT NULL
);
