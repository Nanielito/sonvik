# Publicación de Sonvik

`release-plz` prepara versiones desde Conventional Commits. Es propietario del cambio de versión, `CHANGELOG.md`, el tag `v<semver>` y la publicación en crates.io. `cargo-dist` usa ese tag para crear el GitHub Release y adjuntar archivos portables y checksums SHA-256.

## Configuración única

Daniel Ramirez debe mantener esta configuración en GitHub y crates.io:

1. Iniciar sesión en crates.io con GitHub y verificar el correo electrónico.
2. En la configuración del crate `sonvik`, registrar un Trusted Publisher de GitHub Actions con owner `Nanielito`, repositorio `sonvik`, workflow `release-plz.yml` y sin environment.
3. Crear un fine-grained personal access token limitado al repositorio `Nanielito/sonvik`, con acceso de lectura y escritura a Contents y Pull requests, y guardarlo como `RELEASE_PLZ_TOKEN`. Los PR creados con este token sí disparan el CI del repositorio.
4. En **Settings → Actions → General**, permitir que GitHub Actions cree pull requests.

El job `release` tiene permiso `id-token: write`; release-plz intercambia la identidad OIDC de GitHub por una credencial de crates.io de corta duración. El workflow no usa `CARGO_REGISTRY_TOKEN`. Después de verificar la primera autenticación OIDC, se debe revocar el token temporal usado para `v0.1.0` en crates.io y eliminar el secret de Actions `CARGO_REGISTRY_TOKEN`.

## Flujo de release

1. Cuando quieras proponer una versión, abrí **Actions → Release preparation → Run workflow** y seleccioná `main`.
2. release-plz evalúa los cambios y, si corresponde una versión, abre o actualiza un PR `release-plz-*` con la versión, `Cargo.lock` y changelog propuestos.
3. Se revisa el diff y se espera que el CI pase.
4. Al fusionar ese PR, release-plz publica el crate y crea el tag correspondiente.
5. El tag inicia el workflow de distribución. El GitHub Release se publica solamente cuando todos los builds nativos y jobs de checksums requeridos terminan correctamente.

El job de publicación usa `RELEASE_PLZ_TOKEN` para crear el tag porque los eventos generados con el `GITHUB_TOKEN` predeterminado no pueden iniciar el workflow de distribución. Para recuperar un tag existente sin moverlo ni republicar crates.io, se puede ejecutar manualmente el workflow **Release** indicando el tag `v<semver>`; el workflow valida que el tag, el commit y la versión de Cargo coincidan, y reutiliza cualquier GitHub Release existente.

Para recuperar `v0.1.1`, ejecutá **Release** desde `main` después de integrar la corrección y pasá `v0.1.1` como valor de `tag`. Reintentar el run anterior reutiliza el workflow antiguo. El job `plan` reemplaza `macos-14` por `macos-15` para Apple Silicon porque el tag conserva la configuración original de cargo-dist. Al actualizar cargo-dist, revisá también la comprobación de los tres destinos y del runner de macOS.

Confirmá que el tag sigue en `14970ff`, que la release es pública y estable y que los tres builds terminaron correctamente. Descargá cada archivo portable y su `.sha256` en el mismo directorio y ejecutá `shasum -a 256 -c sonvik-*.sha256` desde allí.

En publicaciones por tag y recuperaciones manuales, el job `host` comprueba los tres archivos portables antes de ejecutar `dist host` y vuelve a comprobar la descarga que recibe `gh release`. Si falta un archivo o su `.sha256`, alguno está vacío o no coinciden el nombre y el hash esperados, el paso se detiene antes de la subida correspondiente.

`release_always = false` limita publicación y creación de tags a commits provenientes del PR de release. Un PR abierto o un push ordinario no publica.

Los archivos de release se construyen para Linux x86_64, macOS Apple Silicon y Windows x86_64. Instaladores, fórmulas de package managers, firma y arquitecturas adicionales no pertenecen al MVP.

## Validación local

Con las dependencias de `requirements-docs.txt` instaladas, ejecutá `python tests/release_archives.py` desde la raíz. La prueba ejecuta los dos controles del workflow con archivos temporales y verifica que rechacen archivos ausentes, vacíos, alterados o con nombres incorrectos en los checksums. No publica artefactos.

Antes de habilitar una publicación:

```bash
cargo package --list
cargo publish --dry-run
dist plan --tag v0.1.0
```

La publicación es permanente: una versión existente no puede sobrescribirse ni eliminarse de crates.io; solamente puede marcarse como retirada.
