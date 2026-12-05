# waitup

Espera a que un puerto TCP o una URL HTTP esté lista y termina. Un binario pequeño para Docker Compose, CI y scripts de despliegue, sin trucos de shell ni `sleep 10`.

[English](README.md) · [Português](README.pt-BR.md) · Español

```console
$ waitup --lang es tcp 127.0.0.1:5432 127.0.0.1:6379 --timeout 10s
waitup: esperando tcp 127.0.0.1:6379 (intento 1, 0.0s)
waitup: tcp 127.0.0.1:5432 respondió tras 0.0s
waitup: esperando tcp 127.0.0.1:6379 (intento 2, 1.0s)
waitup: esperando tcp 127.0.0.1:6379 (intento 3, 2.0s)
waitup: tcp 127.0.0.1:6379 respondió tras 3.0s
waitup: todos los destinos listos tras 3.0s
```

## Instalación

```sh
cargo install --path .
```

Los binarios de Linux, macOS y Windows los genera el workflow de release al enviar una etiqueta `v*`.

## Uso

```text
waitup [OPCIONES] tcp  <HOST:PUERTO>...
waitup [OPCIONES] http <URL>...
```

| Opción | Por defecto | Significado |
| --- | --- | --- |
| `-t, --timeout` | `30s` | Se rinde pasado este tiempo (`30`, `30s`, `500ms`, `2m`) |
| `-i, --interval` | `1s` | Pausa entre intentos |
| `--attempt-timeout` | `5s` | Límite de cada conexión o petición |
| `-e, --expect-status` | `200-399` | Estado que significa listo: `200`, `2xx`, `200-299` o lista separada por comas |
| `-q, --quiet` | apagado | Imprime solo errores |
| `--lang` | de `LC_ALL`/`LANG` | `en`, `pt-BR` o `es` |

Todos los destinos deben estar listos. No se siguen redirecciones: un `301` es una respuesta, y `200-399` la acepta.

Códigos de salida: `0` listo, `1` tiempo agotado, `2` uso inválido.

## Docker Compose

```yaml
services:
  app:
    command: sh -c "waitup tcp db:5432 --timeout 60s && exec ./server"
```

## Qué se valida

- Destinos, duraciones y expresiones de estado se comprueban antes del primer intento; una entrada inválida sale con `2` y un mensaje en el idioma elegido.
- Un destino caído nunca bloquea: cada intento tiene su propio límite.
- Se respeta el plazo, y un timeout cero intenta una vez.
- Pruebas unitarias más pruebas de integración contra servidores TCP y HTTP locales reales.

## Cómo probar

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Decisiones de diseño y referencias en [docs/decisions.md](docs/decisions.md).

## Licencia

MIT
