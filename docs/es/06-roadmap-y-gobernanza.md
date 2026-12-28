# DOC-06 — Roadmap, calidad y gobernanza

| Campo | Valor |
| --- | --- |
| Estado | Aprobado |
| Versión | 0.1.0 |
| Producto objetivo | MVP 0.1.0 |
| Última actualización | 2026-12-28 |

## 1. Estrategia

Entregar verticales ejecutables. El roadmap expresa orden y gates, no fechas ni promesas de versiones futuras.

## 2. Milestones

### M0 — Baseline documental

- Aprobar o corregir DOC-01 a DOC-06 y ADR-001.
- Cerrar decisiones pendientes del schema mínimo.

**Gate:** no hay contradicciones abiertas sobre alcance, CLI, formato ni exit codes.

### M1 — Primer vertical

- Package Rust con lib + bin.
- Carga/validación, variables, HTTP, status assertion y exit codes.
- Test E2E con servidor local.

**Gate:** CU-001, CU-002 y CU-004 pasan offline.

### M2 — Portabilidad y release 0.1.0

- CI en macOS, Linux y Windows.
- CU-003/CU-005, documentación de uso y ejemplos.
- Archivos portables y checksums SHA-256 para Linux x86_64, macOS Apple Silicon y Windows x86_64.

**Gate:** todos los Must del MVP tienen evidencia, los jobs nativos de release producen los tres archivos y checksums requeridos, y no hay secretos en fixtures/output.

### M3 - Stabilization

Cerrar las brechas del MVP. Exigir pruebas offline de redirects y ausencia de reintentos (#40), validación YAML antes del envío (#41) y comportamiento de CLI, transporte y protección de secretos (#42). Para cerrar #20, verificar OIDC y registrar la revocación del token y la eliminación del secreto.

La auditoría de Rust (#47) añade pruebas de regresión para entradas no Unicode, diagnósticos que exponen datos y el límite de lectura de 1 MiB. También requiere acotar las esperas de los servidores de prueba y documentar los errores de la biblioteca.

### M4 - Response Assertions

Propuesta pendiente de aprobación. Una respuesta con status correcto puede contener datos incorrectos. Antes de implementar, aprobar un ADR que amplíe ADR-001 y sincronizar DOC-01 a DOC-05 y los ejemplos en ambos idiomas.

- **Funcionalidad.** Conservar el status obligatorio. Después de comprobarlo, evaluar en orden headers y luego JSON. Comparar nombres de header sin distinguir mayúsculas y exigir que al menos un valor coincida exactamente. Usar JSON Pointer para objetos y arrays con comprobaciones de existencia, tipo e igualdad sin conversión. Un valor nulo existe.
- **Resultados.** Devolver 0 si todo pasa, 1 ante la primera discrepancia (incluido JSON inválido) y 2 ante configuración inválida, error de lectura o exceso del límite. Validar antes de enviar. Informar solo categoría e índice de la comprobación fallida.
- **Calidad.** Mantener los archivos v1 actuales y sus resultados. Leer el body solo si hay comprobaciones JSON pendientes, con límite propuesto de 1 MiB durante la lectura. Probar offline los límites y la ausencia de secretos en ambos canales de salida.
- **Arquitectura.** Extender la validación en `document.rs` y evaluar en la biblioteca con `serde_json`. El resultado público actual solo representa diferencias de status. Revisar la compatibilidad de `RunOutcome` y del esquema antes de fijar la sintaxis. Mantener presentación y códigos en la CLI.

### Candidatos posteriores

Validar cada necesidad con uso real antes de aprobarla. No hay fechas ni versiones asignadas.

- **M5 - Collections** agruparía requests existentes en una ejecución secuencial con resultado global.
- **M6 - Reporting** exportaría resultados de colecciones para CI en JSON o JUnit.
- **M7 - Flows** reutilizaría datos capturados entre pasos de una colección tras definir su alcance y protección.
- **M8 - Developer Experience** priorizaría inicialización, validación local e importación de cURL según las dificultades de adopción.

## 3. Definición de terminado

Una capacidad está terminada cuando:

- implementa flujo principal y errores relevantes;
- tiene la prueba mínima proporcional al riesgo;
- no filtra secretos;
- funciona offline cuando no necesita una API externa;
- actualiza requisitos, casos, datos y ADRs afectados;
- documenta sus límites visibles.

## 4. Estrategia de pruebas

- Unitarias para validación, precedencia y placeholders.
- Integración para métodos, bodies, status, redirects y timeout.
- Un E2E CLI contra servidor local efímero.
- Casos de seguridad para redacción y ausencia de envío tras error local.
- Smoke builds por sistema operativo.
- Un plan de distribución que valida el tag de release, la matriz objetivo, los archivos y checksums antes de publicar.

No se fija cobertura porcentual: se exige evidencia sobre ramas con comportamiento distinto.

### Controles de calidad de Rust (#50)

Antes de abrir un PR, ejecutá los mismos controles que CI desde la raíz del repositorio. El comando de Rustdoc usa sintaxis de shell POSIX. CI lo ejecuta en Linux.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --lib --bins -- -D clippy::unwrap_used -D clippy::expect_used -D clippy::panic
cargo test --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

Revisá que el transporte HTTP no decida el resultado de la aserción y que la biblioteca no dependa de la terminal. Cada rama de comportamiento nueva necesita una prueba offline. Los errores de producción deben propagarse sin exponer datos sensibles. Las pruebas pueden usar `unwrap` para fallar ante errores de preparación.

Para revisar legibilidad, usá también `cargo clippy --all-targets -- -W clippy::pedantic`. Evaluá cada sugerencia y evitá imprimir la salida capturada al fallar una prueba.

## 5. Riesgos

| ID | Riesgo | Impacto | Tratamiento |
| --- | --- | ---: | --- |
| RSK-001 | Rust ralentiza el primer vertical | Medio | Revisar tras M1; cambiar solo con evidencia |
| RSK-002 | YAML ambiguo o difícil de evolucionar | Alto | Schema estricto, versión y ejemplos inválidos |
| RSK-003 | Fuga de secretos | Alto | Entorno, output mínimo y tests de redacción |
| RSK-004 | Scope crece hacia un clon de Postman | Alto | DOC-01 y gates como filtro |
| RSK-005 | Diferencias HTTP entre plataformas | Medio | Tests de integración y CI nativa |
| RSK-006 | Abstracciones para futuros consumidores | Medio | Extraer solo ante segunda implementación |

## 6. Decisiones resueltas

| ID | Decisión | Resolución |
| --- | --- | --- |
| OQ-006 | Matriz mínima de SO/arquitectura | Linux x86_64, macOS Apple Silicon y Windows x86_64 para releases del MVP |

## 7. Versionado

- Producto y documentos usan SemVer independiente.
- `0.x` permite cambios incompatibles documentados.
- Cada archivo canónico declara versión de schema.
- `CHANGELOG.md` se crea con el primer cambio de producto, no antes.

## 8. ADRs

Ruta: `docs/adr/ADR-NNN-titulo.md`. Estados: Propuesto, Aceptado, Rechazado, Reemplazado, Retirado.

Un ADR incluye contexto, opciones, decisión, consecuencias, validación y condición de revisión. Una decisión aceptada no se reescribe sustancialmente: una nueva la reemplaza.

## 9. Gobernanza documental

1. Español es la fuente canónica; inglés se sincroniza en el mismo cambio.
2. Toda modificación actualiza fecha, versión e historial del documento afectado.
3. IDs retirados no se reutilizan.
4. Un cambio normativo revisa trazabilidad e impacto.
5. Una baseline aprobada se etiqueta junto con el producto correspondiente.
6. Los IDs y el significado normativo deben coincidir entre idiomas.

## 10. Historial

| Versión | Fecha | Cambio |
| --- | --- | --- |
| 0.1.0 | 2026-10-16 | Roadmap y gobernanza iniciales |
