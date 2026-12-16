CREATE TABLE neighbors(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    url TEXT,
    alias TEXT
);
