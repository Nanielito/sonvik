# DOC-05 — Diccionario de datos

| Campo | Valor |
| --- | --- |
| Estado | Aprobado |
| Versión | 0.1.1 |
| Producto objetivo | MVP 0.1.0 |
| Última actualización | 2026-12-10 |

## 1. Convenciones

- Los campos desconocidos se rechazan.
- Los documentos declaran `version: 1`.
- Cada documento debe estar en UTF-8 y ocupar como máximo 1 MiB (1 048 576 bytes). El límite se verifica durante la lectura, incluso si se desconoce el tamaño.
- Los mapas de variables contienen strings.
- Un campo omitido usa un default documentado; `null` no equivale automáticamente a omitido.
- El modelo interno puede cambiar sin migración mientras preserve el formato y comportamiento públicos.

## 2. DAT-001 — RequestDocument

| Campo | Tipo | Obligatorio | Regla |
| --- | --- | ---: | --- |
| `version` | integer | Sí | Exactamente `1` |
| `name` | string | No | Se puede omitir o indicar una cadena no vacía. Se rechazan las cadenas vacías y `null`. |
| `request` | Request | Sí | Request válida |
| `expect` | Expectation | Sí | MVP exige status |

## 3. DAT-002 — Request

| Campo | Tipo | Obligatorio | Regla |
| --- | --- | ---: | --- |
| `method` | enum/string | Sí | GET, POST, PUT, PATCH, DELETE, HEAD, OPTIONS |
| `url` | string | Sí | URL HTTP(S) luego de resolver |
| `headers` | map<string,string> | No | Sin nombres inválidos |
| `body.json` | YAML/JSON value | No | Serializado como JSON |
| `timeout_ms` | positive integer | No | Default 30000; rango 1–300000 |

`body.json` admite únicamente valores compatibles con JSON. Sonvik aplica `Content-Type: application/json` si el usuario no lo definió. No se infiere autenticación.

## 4. DAT-003 — Expectation

| Campo | Tipo | Obligatorio | Regla |
| --- | --- | ---: | --- |
| `status` | integer | Sí | 100–599 |

## 5. DAT-004 — EnvironmentDocument

| Campo | Tipo | Obligatorio | Regla |
| --- | --- | ---: | --- |
| `version` | integer | Sí | Exactamente `1` |
| `variables` | map<string,string> | Sí | Nombres válidos y únicos |

Un environment no es un secret store. El repositorio DEBERÍA ignorar archivos locales que el usuario decida crear, pero el formato no marcará valores como secretos en el MVP.

## 6. DAT-005 — Resultado de ejecución

La biblioteca retorna `Result<RunOutcome, Error>`. Este dato vive en memoria durante la ejecución.

| Resultado | Datos |
| --- | --- |
| `Ok(Passed)` | Status recibido y duración. |
| `Ok(AssertionFailed)` | Status esperado, status recibido y duración. |
| `Err(Error)` | Categoría de configuración, variables o transporte y mensaje. Un timeout pertenece a transporte. |

## 7. Ejemplo válido

```yaml
version: 1
name: Health check
request:
  method: GET
  url: "{{baseUrl}}/health"
  headers:
    Accept: application/json
  timeout_ms: 5000
expect:
  status: 200
```

## 8. Ejemplo inválido

```yaml
# Sin versión
request: { method: GET, url: https://example.test }
expect: { status: 200 }
```

## 9. Decisiones pendientes antes de congelar v1

- Tratamiento de múltiples valores de un mismo header.

## 10. Historial

| Versión | Fecha | Cambio |
| --- | --- | --- |
| 0.1.0 | 2026-10-16 | Modelo mínimo inicial |
| 0.1.1 | 2026-12-10 | Describe los resultados y errores que expone la biblioteca. |
