# waitup

Espera uma porta TCP ou um endpoint HTTP ficar pronto e sai com código `0`
(`2` em timeout, `1` em erro de uso). Feito para Docker Compose, scripts de
CI e deploy em VPS.

```sh
waitup tcp db:5432 --timeout 30s && ./app
waitup http http://localhost:8080/health --timeout 60s
waitup tcp redis:6379 -q || echo "redis não subiu"
```

Não existe modo "rodar o comando depois": um wrapper que roda o comando
mesmo após o timeout esconde a falha. Encadeie com `&&` e o portão continua
sendo portão. Flags: `-t/--timeout`, `-i/--interval`, `--expect-status`,
`--follow-redirects`, `-q/--quiet`, `--lang en|pt-BR|es` (padrão: `LANG`).

![waitup em português, terminal estreito](capturas/terminal-390.png)

Documentação completa em inglês no [README.md](README.md). Licença MIT.
