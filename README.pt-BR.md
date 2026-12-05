# waitup

Espera uma porta TCP ou uma URL HTTP ficar pronta e sai. Um binário pequeno para Docker Compose, CI e scripts de deploy, sem gambiarra de shell e sem `sleep 10`.

[English](README.md) · Português · [Español](README.es.md)

```console
$ waitup --lang pt-BR tcp 127.0.0.1:5432 127.0.0.1:6379 --timeout 10s
waitup: aguardando tcp 127.0.0.1:6379 (tentativa 1, 0.0s)
waitup: tcp 127.0.0.1:5432 respondeu após 0.0s
waitup: aguardando tcp 127.0.0.1:6379 (tentativa 2, 1.0s)
waitup: aguardando tcp 127.0.0.1:6379 (tentativa 3, 2.0s)
waitup: tcp 127.0.0.1:6379 respondeu após 3.0s
waitup: todos os destinos prontos após 3.0s
```

## Instalação

```sh
cargo install --path .
```

Os binários de Linux, macOS e Windows são gerados pelo workflow de release quando uma tag `v*` é enviada.

## Uso

```text
waitup [OPÇÕES] tcp  <HOST:PORTA>...
waitup [OPÇÕES] http <URL>...
```

| Opção | Padrão | Significado |
| --- | --- | --- |
| `-t, --timeout` | `30s` | Desiste depois deste tempo (`30`, `30s`, `500ms`, `2m`) |
| `-i, --interval` | `1s` | Pausa entre tentativas |
| `--attempt-timeout` | `5s` | Limite de cada conexão ou requisição |
| `-e, --expect-status` | `200-399` | Status que significa pronto: `200`, `2xx`, `200-299` ou lista com vírgulas |
| `-q, --quiet` | desligado | Imprime só erros |
| `--lang` | de `LC_ALL`/`LANG` | `en`, `pt-BR` ou `es` |

Todos os destinos precisam estar prontos. Redirecionamentos não são seguidos: um `301` é uma resposta, e `200-399` o aceita.

Códigos de saída: `0` pronto, `1` tempo esgotado, `2` uso inválido.

## Docker Compose

```yaml
services:
  app:
    command: sh -c "waitup tcp db:5432 --timeout 60s && exec ./server"
```

## O que é validado

- Destinos, durações e expressões de status são checados antes da primeira tentativa; entrada inválida sai com `2` e mensagem no idioma escolhido.
- Um destino fora do ar nunca trava: cada tentativa tem o próprio limite.
- O prazo é respeitado, e timeout zero ainda tenta uma vez.
- Testes unitários mais testes de integração contra servidores TCP e HTTP locais reais.

## Como testar

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Decisões de projeto e referências em [docs/decisions.md](docs/decisions.md).

## Licença

MIT
