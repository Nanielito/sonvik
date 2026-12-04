# Documentación en español

Esta es la fuente canónica. El [brief del proyecto](project-brief.md) conserva el contexto inicial; para la baseline normativa aprobada, comience por [Visión y alcance](01-vision-y-alcance.md) y continúe en orden numérico.

## Demo local

Con Python 3 y Rust 1.89 o posterior, abrí dos terminales en la raíz del repositorio. En la primera, levantá el servidor local:

```bash
python3 -m http.server 8081 --bind 127.0.0.1 --directory examples
```

En Windows, usá `py -3` si `python3` no está disponible.

En la segunda, ejecutá la demo:

```bash
cargo run -- run examples/demo.yaml
```

Sonvik pide `/request.yaml` y muestra `PASS 200` con la duración y código de salida `0`. Para ver un fallo, cambiá temporalmente `expect.status` a `404` en `examples/demo.yaml` y repetí el comando. Sonvik muestra `FAIL expected 404, received 200` y termina con código `1`.

Restaurá el `200` y detené el servidor con `Ctrl+C`. Si el puerto `8081` está ocupado, elegí otro y actualizá la URL en `examples/demo.yaml`.

### Enviar un body JSON

Desde la raíz del repositorio, ejecutá `python3 examples/demo-server.py` en la primera terminal. En Windows, usá `py -3` si hace falta. El servidor escucha en `127.0.0.1:8080`, así que el puerto `8080` debe estar libre.

En la segunda terminal, ejecutá ambas requests:

```bash
cargo run -- run examples/request.yaml --env examples/environment.yaml
cargo run -- run examples/request-invalid.yaml --env examples/environment.yaml
```

Ambas requests obtienen `baseUrl` del archivo de ambiente. La primera envía un nombre y muestra `PASS 201`. La segunda envía un nombre vacío y muestra `PASS 400`. Ambas terminan con código `0` porque la respuesta coincide con el status esperado. Detené el servidor con `Ctrl+C`.
