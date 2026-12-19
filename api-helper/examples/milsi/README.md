# API на MilsiOS

Из корня репозитория запустите сервер через Cargo. Нужен Rust 1.88 или новее.

```sh
cargo run --locked --manifest-path api-helper/Cargo.toml --example milsi
```

Откройте любой адрес из таблицы в браузере. Чтобы остановить сервер, нажмите Ctrl+C.

| GET | Что вернёт сервер |
| --- | --- |
| [/hello](http://localhost:3000/hello) | Приветствие и код языка `ru` |
| [/status](http://localhost:3000/status) | `{"status":"ok","application":"MyRuSite"}` |
| [/health](http://localhost:3000/health) | Текст `ok` |
| [/missing](http://localhost:3000/missing) | HTTP 404 и `{"error":"route not found"}` |

В [main.rs](main.rs) функция `app()` задаёт имя приложения и маршруты.
Чтобы сменить имя, замените `MyRuSite` в вызове `.set("app_name", "MyRuSite")`.
Обработчик `status` читает его из общего состояния при каждом запросе.

## Как добавить маршрут

Вставьте строку в цепочку после `.get("/status", status)` и перезапустите сервер.

```rust
.get("/version", ok(json!({ "version": "1.0" })))
```

Теперь откройте [http://localhost:3000/version](http://localhost:3000/version).
Для обработки данных запроса вместо готового ответа передайте асинхронную функцию.
Пример POST есть в [документации библиотеки](../../README.md#quick-start).

## Адрес и порт

По умолчанию сервер слушает все сетевые интерфейсы IPv4 на порту 3000.
Для доступа только с этого компьютера замените `0.0.0.0` на `127.0.0.1` в `.serve(...)`.
Если порт занят, задайте `let port = 3001;` и откройте ссылку из терминала.
