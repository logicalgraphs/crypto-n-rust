pub mod utils;
pub mod async_utils;
pub mod cli_utils;
pub mod csv_utils;
pub mod currency;
pub mod date_utils;
pub mod err_utils;
pub mod file_utils;
pub mod html_utils;
pub mod json_utils;
pub mod list_utils;
pub mod matrix_utils;
pub mod num_utils;
pub mod num;
pub mod parse_utils;
pub mod report_utils;
pub mod rest_utils;
pub mod stream_utils;
pub mod string_utils;
pub mod table_utils;
pub mod tuple_utils;
pub mod types;

// -- Debug logging -----------------------------------------------------------

#[macro_export]
macro_rules! debug {
    ($fn_name:expr, $enabled:expr) => {
        // We define a local helper macro in the current scope that avoids 
        // nested repetition syntax.
        // It maps a flat token slice straight down into println!
        fn the_time() -> String {
           use chrono::Local;
           let ima = Local::now();
           format!("{}", ima.format("%Y-%m-%d %H:%M:%S"))
        }
        #[allow(unused_macros)]
        macro_rules! log {
            ($fmt:expr) => {
                if $enabled {
                    println!(
                       concat!("\x1b[32m[{} {}::", $fn_name,
                               ":{}]\x1b[0m ", $fmt),
                       the_time(), module_path!(), line!()
                    );
                }
            };
            ($fmt:expr, $arg1:expr) => {
                if $enabled {
                    println!(
                       concat!("\x1b[32m[{} {}::", $fn_name,
                               ":{}]\x1b[0m ", $fmt),
                       the_time(), module_path!(), line!(),
                       $arg1
                    );
                }
            };
            ($fmt:expr, $arg1:expr, $arg2:expr) => {
                if $enabled {
                    println!(
                       concat!("\x1b[32m[{} {}::", $fn_name,
                               ":{}]\x1b[0m ", $fmt),
                       the_time(), module_path!(), line!(),
                       $arg1,
                       $arg2
                    );
                }
            };
            ($fmt:expr, $arg1:expr, $arg2:expr, $arg3:expr) => {
                if $enabled {
                    println!(
                       concat!("\x1b[32m[{} {}::", $fn_name,
                               ":{}]\x1b[0m ", $fmt),
                       the_time(), module_path!(), line!(),
                       $arg1,
                       $arg2,
                       $arg3
                    );
                }
            };
        }
        #[allow(unused_macros)]
        macro_rules! spew {
           // you must import csv_utils::{ CsvHeader, CsvWriter, List_csv }
           ($hdr:expr, $rows:expr) => {
              log!("{}:\n{}", $hdr, list_csv($rows, true));
           }
        }
        #[allow(unused_macros)]
        macro_rules! ser {
           // import csv_utils::as_csv and be in an ErrStr-context
           ($hdr:expr, $rows:expr) => {
              log!("{}:\n{}", $hdr, as_csv($rows, true)?);
           }
        }
    };
}

/*

This 'elegant' version gets the following compile error on expansion:

error: attempted to repeat an expression containing no syntax variables 
matched as repeating at this depth

And appears to be due to nesting macros

#[macro_export]
macro_rules! debug {
    ($fn_name:expr, $enabled:expr) => {
        // We create a tiny local closure named `log` 
        let log = |args: std::fmt::Arguments| {
            if $enabled {
                eprintln!("[{}::{}] {}",
                          module_path!(), $fn_name, args);
            }
        };
        // A helper macro that cleanly wraps everything via format_args!
        // This does not trigger the depth repetition error
        #[allow(unused_macros)]
        macro_rules! log {
            ($fmt:expr $(, $arg:expr)*) => {
                log(format_args!($fmt $(, $arg)*))
            };
        }
    };
}
*/

// -- Get the arguments from the shell and add a banner, too! -----------------

#[macro_export]
macro_rules! parse_args_add_banner {
    ($struct_type:ty) => {
        $crate::__parse_args_impl!($struct_type, false)
    };
}

#[macro_export]
macro_rules! parse_args_print_banner {
    ($struct_type:ty) => {
        $crate::__parse_args_impl!($struct_type, true)
    };
}

// Hidden helper macro that handles the shared clap parsing logic
#[doc(hidden)]
#[macro_export]
macro_rules! __parse_args_impl {
   ($struct_type:ty, $print:expr) => {{
      let cmd = <$struct_type as ::clap::CommandFactory>::command();
      let custom_banner = generate_banner(&cmd);
      let thunk = cmd.about(custom_banner.clone())
                     .long_about(custom_banner.clone())
                     .get_matches();
      let args =
         <$struct_type as ::clap::FromArgMatches>::from_arg_matches(&thunk)
                     .unwrap_or_else(|e| e.exit());
      if $print { println!("{}", custom_banner); }
      args
    }};
}

// -- Iterative Development ---------------------------------------------------

#[macro_export] macro_rules! not_implemented {
    ($reason:literal) => {
        panic!("Not Implemented: {}", $reason)
    };
    ($reason:literal, $($arg:expr),* $(,)?) => {{
        // The $(let _ = $arg;)* block acts as a value-sink for any number 
        // of expressions of any type before panicking.
        $(let _ = $arg;)*
        panic!("Not Implemented: {}", $reason)
    }};
}

// -- Category Theory ---------------------------------------------------------

// from Kirill A. Khalitov on Stack Overflow
// https://stackoverflow.com/questions/45786955/how-to-compose-functions-in-rust

#[macro_export] macro_rules! compose {
   ($f: expr) => { move |g: fn(_) -> _| move |x: _| $f(g(x)) };
}

// -- Testing Framework -------------------------------------------------------

#[macro_export] macro_rules! cond {
   (if true { $($t:tt)* } else { $($f:tt)* }) => { $($t)* };
   (if false { $($t:tt)* } else { $($f:tt)* }) => { $($f)* };
}

#[macro_export] macro_rules! create_testing {
   ($mod_name:expr) => {
      create_testing!(@impl $mod_name, "".to_string());
   };
   ($mod_name:expr, $descr:expr) => {
      create_testing!(@impl $mod_name, ::std::format!("{}", $descr));
   };
   (@impl $mod_name:expr, $description:expr) => {
      #[test] fn runoff() {
         let d = if $description.is_empty() {
            "".to_string()
         } else {
            ::std::format!("\n{}\n", $description)
         };
         ::std::println!("{} functional tests\n{d}", $mod_name);
      }
      #[allow(unused_macros)] macro_rules! run {
          ($fn_name:expr, $test:expr, $code:expr) => {
             run!(@impl $fn_name, format!("{}", $test), $code);
          };
          ($fn_name:expr, $code:expr) => {
             run!(@impl $fn_name, "".to_string(), $code);
          };
          (@impl $fn_name:expr, $test_str:expr, $code:expr) => {
              run_helper!($fn_name, $test_str, $code);
          };
      }

      #[allow(unused_macros)] macro_rules! run_with {
          ($fn_name:expr, $descr:expr, $t:expr, $f:expr) => {
              run_with!(@impl $fn_name, format!("{}", $descr), $t, $f);
          };
          ($fn_name:expr, $t:expr, $f:expr) => {
              run_with!(@impl $fn_name, "".to_string(), $t, $f);
          };
          (@impl $fn_name:expr, $descr:expr, $t:expr, $f:expr) => {
              run_helper!($fn_name, $descr, {
                 let res = $f($t);
                 println!("\tinput: {:?}, function: {}, result: {}",
                          $t, $fn_name, res);
              });
          };
      }
      #[allow(unused_macros)] macro_rules! run_helper {
         ($fn_name:expr, $descr:expr, $code:expr) => {
            paste! {
               #[test] fn [<run_ $fn_name>]() -> ErrStr<()> {
                  let name = format!("{}::run_{}{}",
                                     $mod_name, $fn_name, $descr);
                  println!("{name} functional test\n");
                  let _ = $code;
                  println!("\n{name}:...ok\n");
                  Ok(())
               }
            }
         };
      }
   };
}
