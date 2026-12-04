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
