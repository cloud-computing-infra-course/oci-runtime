# OCI runtime на Rust

## Настройка окружения

1. Установите Rust через [`rustup`](https://www.rust-lang.org/tools/install).

2. Установите nightly toolchain. В репозитории есть `rust-toolchain.toml`, поэтому Cargo будет автоматически использовать нужный toolchain, если он установлен.

```console
$ rustup toolchain install nightly
```

3. Установите стандартную библиотеку для статической Linux-сборки:

```console
$ rustup target add x86_64-unknown-linux-musl
```

4. Проверьте, что работает `cargo`:

```console
$ cargo --version
cargo 1.97.0-nightly (eb9b60f1f 2026-04-24)
```

5. Для интеграционных тестов нужен Docker. Установите [Docker Engine](https://docs.docker.com/engine/install/) или [rootless Docker](https://docs.docker.com/engine/security/rootless/).

6. Проверьте, что собирается тестовый образ:

```console
$ cargo test -p runr_integration_test build_image
```

7. Настройте редактор:

- Для [VS Code](https://code.visualstudio.com) установите [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=matklad.rust-analyzer) и, по желанию, [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb).
- Для другого редактора установите `rust-analyzer` и настройте его по [инструкции](https://rust-analyzer.github.io/book/other_editors.html).

```console
$ rustup component add rust-analyzer
```

## Тесты

Полный набор интеграционных тестов:

```console
$ cargo test -p runr_integration_test
```

Один конкретный тест:

```console
$ cargo test -p runr_integration_test default
```

Быстрая проверка компиляции без запуска тестов:

```console
$ cargo check -p runr
```

Перед сдачей полезно также запустить форматирование и линтер:

```console
$ cargo fmt --check
$ cargo clippy -p runr --all-targets
```

## Обработка ошибок в Rust

В этом проекте почти все функции, которые могут завершиться ошибкой, возвращают `Result`.

```rust
fn load_config(path: &Path) -> anyhow::Result<Spec> {
    let spec = Spec::load(path).context("load OCI spec")?;
    Ok(spec)
}
```

Что здесь важно:

- `Result<T, E>` означает “или значение типа `T`, или ошибка типа `E`”.
- `anyhow::Result<T>` это короткая запись для `Result<T, anyhow::Error>`. Она удобна в приложениях и учебных проектах, где не нужно создавать собственную иерархию ошибок.
- Оператор `?` возвращает ошибку из текущей функции наверх, если операция не удалась.
- `.context("...")` добавляет к низкоуровневой ошибке понятное описание шага, на котором она произошла.
- `.with_context(|| format!("..."))` используйте, когда сообщение нужно собрать из переменных.
- `anyhow!`, `bail!` и `ensure!` помогают создавать ошибки и проверять условия.

Пример:

```rust
use anyhow::{Context, ensure};

fn read_non_empty(path: &Path) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("read {path:?}"))?;
    ensure!(!text.is_empty(), "{path:?} is empty");
    Ok(text)
}
```

Документация: [`anyhow 1.0.99`](https://docs.rs/crate/anyhow/=1.0.99).

Backtrace в ошибках включается так:

```console
$ RUNR_BACKTRACE=1 cargo test -p runr_integration_test default
```

Это добавит в ошибки стек вызовов. Иногда может быть полезно, но сделает сообщения об ошибках сильно больше и менее читаемыми.
Предпочитайте `.context`.

## Логирование и отладка

Для логов используйте макросы из crate `log`:

```rust
log::info!("created container {id}");
log::debug!("state path: {state_path:?}");
```

Уровни логирования, от более важного к более подробному: `error!`, `warn!`, `info!`, `debug!`, `trace!`. В тестах `runr` уровень задается переменной `RUNR_LOG`:

```console
$ RUNR_LOG=debug cargo test -p runr_integration_test default
```

Если тест падает, то печатается содержимое `/runr.log`, поэтому в runtime можно спокойно добавлять диагностические логи.  

Документация: [`log 0.4.29`](https://docs.rs/log/0.4.29/log/).

## Форматирование строк

Rust использует один и тот же синтаксис форматирования в `format!`, `println!`, `log::debug!` и похожих макросах:

```rust
println!("container id: {}", id);
println!("path: {:?}", path);
log::debug!("mount {source:?} to {target:?}");
```

- `{}` печатает значение через обычное отображение (`Display`).
- `{:?}` печатает отладочное представление (`Debug`).
- `{name}` и `{name:?}` позволяют подставлять локальные переменные по имени.

## Практические советы

- Если ошибка компилятора непонятна, сначала прочитайте первую ошибку. Остальные часто являются следствием первой.
- Предпочитайте `Path`/`PathBuf` строкам для путей.
- Не игнорируйте ошибки через `unwrap()` и `expect()`. Возвращайте `Result` и добавляйте контекст.
- Логи лучше писать вокруг границ системных действий: чтение `config.json`, создание namespace, mount, `chroot`, запуск процесса, отправка сигнала.

Описание первого задания находится в [`runr/README.md`](runr/README.md).
