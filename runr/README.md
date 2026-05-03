# Задание: минимальный OCI runtime

`runr` - это учебный OCI runtime для Linux. На вход он получает уже подготовленный OCI bundle: директорию с `config.json` и корневой файловой системой (rootfs). Задача runtime - прочитать конфигурацию, подготовить изоляцию и запустить процесс внутри контейнера.

Цель задания - разобраться, как контейнерный runtime использует обычные Linux-механизмы: пространства имен (namespaces), монтирования (mounts), `chroot`, лимиты ресурсов процесса (rlimits), capabilities и состояние контейнера.

## Общий поток выполнения

OCI runtime имеет набор команд жизненного цикла. В `runr` они реализованы в `runr/src/main.rs` и `runr/src/lifecycle.rs`.

- `create <id>` читает `config.json`, создает runtime-директорию, сохраняет `state.json`, подготавливает пространства имен (namespaces), запускает внутреннюю команду `init` и переводит контейнер в состояние `created`. Если передан `--pid-file`, туда записывается PID созданного процесса.
- `start <id>` проверяет, что контейнер находится в состоянии `created`, открывает FIFO для синхронизации и разрешает `init` продолжить запуск. После этого состояние становится `running`.
- `init` - внутренняя команда runtime. Она не является частью пользовательского интерфейса. Она выполняет настройку внутри будущего контейнера: hostname, mounts, devices, rlimits, `chroot`, текущую директорию, capabilities и environment. Затем она запускает процесс из `process.args`.
- `state <id>` читает `state.json`, проверяет, жив ли процесс, и печатает OCI-состояние.
- `kill <id> [signal]` отправляет сигнал процессу контейнера. Поддерживаются числовые сигналы, имена вроде `KILL` и полные имена вроде `SIGKILL`.
- `delete <id>` удаляет runtime-директорию контейнера. С `--force` команда может сначала остановить живой контейнер.
- `run <id>` это удобная команда: `create`, затем сразу `start`.

Важная идея: `create` и `start` разделены. После `create` процесс `init` уже существует, но ждет разрешения через FIFO.

## Где читать спецификацию OCI

Для этого задания достаточно следующих частей спецификации:

- [OCI bundle](https://github.com/opencontainers/runtime-spec/blob/main/bundle.md): что такое директория bundle и где лежит `config.json`.
- [Runtime lifecycle](https://github.com/opencontainers/runtime-spec/blob/main/runtime.md): команды `create`, `start`, `state`, `kill`, `delete` и состояния контейнера.
- [Config](https://github.com/opencontainers/runtime-spec/blob/main/config.md): `root`, `mounts`, `process`, `cwd`, `env`, `args`, `rlimits`.
- [Linux config](https://github.com/opencontainers/runtime-spec/blob/main/config-linux.md): `namespaces`, UID/GID mappings, devices, capabilities.
- [Linux runtime](https://github.com/opencontainers/runtime-spec/blob/main/runtime-linux.md): Linux-specific поведение runtime.

## Linux и POSIX справочники

OCI runtime в итоге вызывает обычные Linux/POSIX API. Полезные страницы:

- [`namespaces(7)`](https://man7.org/linux/man-pages/man7/namespaces.7.html) и [`unshare(2)`](https://www.man7.org/linux/man-pages/man2/unshare.2.html) - пространства имен (namespaces).
- [`mount(2)`](https://man7.org/linux/man-pages/man2/mount.2.html) - монтирования и mount flags.
- [`chroot(2)`](https://man7.org/linux/man-pages/man2/chroot.2.html) - смена корня файловой системы.
- [`sethostname(2)`](https://man7.org/linux/man-pages/man2/sethostname.2.html) - hostname в UTS namespace.
- [`capabilities(7)`](https://man7.org/linux/man-pages/man7/capabilities.7.html) - Linux capabilities.
- [`getrlimit(2)` / `setrlimit(2)`](https://man7.org/linux/man-pages/man2/getrlimit.2.html) - лимиты ресурсов процесса.
- [`kill(2)`](https://man7.org/linux/man-pages/man2/kill.2.html) - отправка сигналов.
- [`mkfifo(3)`](https://www.man7.org/linux/man-pages/man3/mkfifo.3.html) - FIFO как именованный pipe.
- [`proc_pid(5)`](https://man7.org/linux/man-pages/man5/proc_pid.5.html) и [`proc_pid_stat(5)`](https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html) - информация о процессах в `/proc`.

## Крейты, которые используются в `runr`

Библиотеки в расте называют крейтами. В этом проекте мы будем использовать следующие:

### `nix`

[`nix 0.31.2`](https://docs.rs/nix/0.31.2/nix/) дает Rust-обертки над Unix/Linux API. В этом проекте он нужен почти для всех системных действий:

```rust
use nix::sched::{CloneFlags, unshare};

unshare(CloneFlags::CLONE_NEWUTS | CloneFlags::CLONE_NEWNS)?;
```

```rust
use nix::mount::{MsFlags, mount};

mount(
    Some("proc"),
    "/proc",
    Some("proc"),
    MsFlags::empty(),
    None::<&str>,
)?;
```

### `caps`

[`caps 0.5.6`](https://docs.rs/caps/0.5.6/caps/) используется для Linux capabilities:

```rust
use caps::{CapSet, Capability};

caps::drop(None, CapSet::Bounding, Capability::CAP_SYS_ADMIN)?;
```

OCI задает capabilities своими enum-значениями, а crate `caps` ожидает свои. Поэтому в коде есть явное отображение одного enum в другой.

### `oci-spec`

[`oci-spec 0.9.0`](https://docs.rs/oci-spec/0.9.0/oci_spec/runtime/) дает Rust-типы для `config.json` и `state.json`:

```rust
use oci_spec::runtime::Spec;

let spec = Spec::load("config.json")?;
let process = spec.process();
```

### `std`

Не все нужно делать через внешние креты. Используйте стандартную библиотеку, когда она подходит:

- `std::fs` для файлов и директорий;
- `std::path::{Path, PathBuf}` для путей;
- `std::process::Command` для запуска процессов;
- `std::io::{Read, Write}` для FIFO и файлов;
- `std::os::unix` для Unix-specific расширений.

## Логи в тестах

`runr` может безопасно писать диагностические логи через `log::debug!`, `log::info!` и остальные макросы. Runtime пишет их в `/runr.log` внутри тестирующего контейнера. Если тест падает, собержимое этого файла выводится вместе с stdout/stderr теста.

Уровень логов задается переменной `RUNR_LOG`:

```console
$ RUNR_LOG=debug cargo test -p runr_integration_test start
```

Backtrace включается переменной `RUNR_BACKTRACE`:

```console
$ RUNR_BACKTRACE=1 cargo test -p runr_integration_test start
```

## Подход к реализации

- Добавляйте `.context()` к операциям, которые общаются с файловой системой или ядром. Ошибка `Operation not permitted` без контекста почти бесполезна.
- Не используйте `unwrap()` для runtime-логики. Если поле обязательно по OCI spec, верните ошибку через `anyhow!` или `ensure!`.
- Для вашего удобства вы можете логировать параметры системных действий: какие namespace flags, какой mount source/target, какой signal, какой state transition, ~~какой fabric, сколько details~~.
- Для путей внутри rootfs аккуратно различайте путь на host и путь внутри container. OCI `mount.destination` описывает путь внутри container.
