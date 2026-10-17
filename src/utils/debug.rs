#[macro_export]
macro_rules! log {
    ( $( $arg:tt )* ) => {
        println!("\x1b[32m\x1b[1m[{}]\x1b[0m {}\x1b[0m", chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"), format_args!($($arg)*));
    };
}

#[macro_export]
macro_rules! log_err {
    ( $( $arg:tt )* ) => {
        println!("\x1b[31m\x1b[1m[{}]\x1b[0m {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"), format_args!($($arg)*))
    };
}