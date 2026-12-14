# waitup

Espera a que un puerto TCP o un endpoint HTTP esté listo y sale con código
`0` (`2` si se agota el tiempo, `1` en error de uso). Pensado para Docker
Compose, scripts de CI y despliegues en VPS.

```sh
waitup tcp db:5432 --timeout 30s && ./app
waitup http http://localhost:8080/health --timeout 60s
waitup tcp redis:6379 -q || echo "redis no arrancó"
```

No hay modo "ejecutar el comando después": un envoltorio que ejecuta el
comando tras el timeout esconde el fallo. Encadene con `&&`. Opciones:
`-t/--timeout`, `-i/--interval`, `--expect-status`, `--follow-redirects`,
`-q/--quiet`, `--lang en|pt-BR|es` (por defecto: `LANG`).

![Ayuda de waitup en español](capturas/help-es-1440.png)

Documentación completa en inglés en [README.md](README.md). Licencia MIT.
