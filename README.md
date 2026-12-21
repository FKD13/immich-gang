# Immich Gang

## Dev

### Regenerating the cornucipia client

After editing the migrations or queries, you chould regenerate the client. Can be done using the following command.

```sh
cornucopia live --async true --destination db/cornucopia postgres://<user>:<pass>@127.0.0.1/<db>
```
