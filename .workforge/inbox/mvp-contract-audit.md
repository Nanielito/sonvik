# Brechas del contrato de verificación HTTP

## Cumplir la política de redirects y reintentos del MVP

Technical reference: docs/es/02-especificacion-de-requisitos.md#2-requisitos-funcionales

RF-031 y RF-032 requieren cero reintentos automáticos, hasta cinco redirects y rechazo de downgrade. La política actual cuenta la URL inicial en el umbral y el cliente conserva los reintentos predeterminados de reqwest.

- [id: redirect-boundary] Verificar offline que se siguen cinco redirects y que se rechaza el sexto con código 2.
- [id: reject-downgrade] Verificar offline el rechazo de un redirect HTTPS a HTTP.
- [id: disable-retries] Desactivar los reintentos automáticos y verificar que un fallo de protocolo elegible para reintento termina sin reenviar la misma request.

## Completar la validación del esquema YAML v1

Technical reference: docs/es/05-diccionario-de-datos.md#2-dat-001--requestdocument
Technical reference: docs/adr/ADR-001-mvp-architecture.md

DAT-001 exige un nombre no vacío cuando se incluye. El cargador lo deserializa como campo opcional sin validarlo. La suite tampoco acredita los límites y rechazos que promete el esquema.

- [id: nonempty-name] Rechazar un nombre vacío antes de enviar y aceptar un nombre válido o un nombre omitido.
- [id: yaml-boundaries] Comprobar offline versión, campos desconocidos, límite de 1 MiB y tipos de ambos documentos, además de los límites de status y timeout, con código 2 y sin tráfico ante errores locales.

## Completar la evidencia offline del contrato HTTP y CLI

Technical reference: docs/es/02-especificacion-de-requisitos.md
Technical reference: docs/es/03-casos-de-uso.md

La suite actual prueba POST con JSON, los tres exit codes en escenarios básicos e interpolación unitaria. Quedan casos del contrato sin evidencia ejecutable.

- [id: request-variants] Verificar los seis métodos restantes, headers y la CLI sin archivo de environment.
- [id: variable-sources] Verificar precedencia de las tres fuentes, sustitución en headers y JSON anidado, y ausencia de tráfico si falta una variable o su placeholder es inválido.
- [id: transport-errors] Verificar timeout configurable y error de transporte con código 2.
- [id: redact-output] Verificar que valores sensibles de prueba inyectados por entorno, headers y bodies quedan fuera de stdout y stderr en éxito, assertion fallida y errores relevantes.
