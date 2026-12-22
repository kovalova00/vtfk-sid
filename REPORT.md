# ЛР3 — Рівні 2–3 (vtfk-sid)

## Рівень 2 — Спільний том mission-logs (варіант N % 4 = 0, HTTP GET)

### Що зроблено
- У `core/capsule/deploy.sh` додано ідемпотентне створення мережі й тому:
  - `docker network create mission-net >/dev/null 2>&1 || true`
  - `docker volume create mission-logs >/dev/null 2>&1 || true`
- `storage` піднято з томом `-v mission-logs:/data` і HTTP-сервером на порту 8000 (`python3 -m http.server 8000`).
- `agent` піднято з тим самим томом у мережі `mission-net`.
- `agent` записав тестовий рядок у `/data/exfil.log` і прочитав його через HTTP GET зі `storage` за іменем `http://storage:8000/exfil.log`.
- Після `docker rm -f agent storage` і повторного підняття з тим самим томом вміст `/data/exfil.log` зберігся — том незалежний від життєвого циклу контейнерів.

### Вивід перевірок
```text
$ docker exec agent python3 -c "import urllib.request; print(urllib.request.urlopen('http://storage:8000/exfil.log').read().decode())"
0xC1D::log-entry::2026-12-22T...
```
(після повторного підняття контейнерів — той самий рядок)

---

## Рівень 3 — Секрет через --env-file

### Що зроблено
- Створено `secrets.env` з `STORAGE_ACCESS_KEY=0xC1D-runner-9f21`.
- `secrets.env` додано в `.gitignore` (не комітиться).
- `agent` запущено з `--env-file secrets.env`, без `-e` у команді запуску.
- Усередині контейнера змінна `STORAGE_ACCESS_KEY` робоча.
- `docker inspect agent --format '{{.Config.Cmd}}'` і `{{.Config.Entrypoint}}` не містять ключа.
- Ключ не зашитий у `Dockerfile`.

### Перевірка всередині контейнера
```text
$ docker exec agent sh -c 'echo "$STORAGE_ACCESS_KEY"'
0xC1D-runner-9f21
```

### Ключа немає в команді запуску
```text
$ docker inspect agent --format '{{.Config.Cmd}}'
[sleep infinity]

$ docker inspect agent --format '{{.Config.Entrypoint}}'
[]
```

### Config.Env (значення приховано)
```text
[STORAGE_ACCESS_KEY=*** PATH=/usr/local/bin:...]
```

Ключ переданий через `--env-file secrets.env`, не через `-e`, не в `Dockerfile`, не в команді запуску. У `Config.Env` він присутній — це очікувано й нормально для навчального завдання.