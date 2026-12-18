use {
  ariadne::{Color, IndexType, Label, Report, ReportKind},
  ast::{AssignmentTarget, BinaryOp, Expression, Program, Statement, UnaryOp},
  chumsky::prelude::*,
  completion::Completion,
  context::Context,
  decimal::Decimal,
  frame::Frame,
  gc::{Finalize, GcCell, Trace},
  imbl::{GenericVector, shared_ptr::RcK},
  rug::{
    Complete, Float, Integer, Rational,
    float::{Constant, Round},
    integer::MiniInteger,
    ops::{AssignRound, Pow, PowAssignRound},
  },
  std::{
    cell::RefCell,
    cmp::Ordering,
    collections::HashMap,
    fmt::{self, Debug, Display, Formatter},
    hash::{Hash, Hasher},
    io::{self, BufRead, BufReader, Write},
    iter::once,
    num::NonZeroUsize,
    ops::Range,
    rc::Rc,
    sync::Arc,
  },
};

pub use crate::{
  builtin::Builtin, builtin_arity::BuiltinArity,
  builtin_function::BuiltinFunction,
  builtin_function_payload::BuiltinFunctionPayload, config::Config,
  environment::Environment, error::Error, evaluation::Evaluation,
  evaluator::Evaluator, function::Function, number::Number, parser::parse,
  source::Source, span::Span, user_function::UserFunction, value::Value,
};

pub use {
  gc::Gc,
  lexer::{Token, lex},
};

pub type List = GenericVector<Value, RcK>;
pub type Result<T = (), E = Error> = std::result::Result<T, E>;
pub type Spanned<T> = (T, Span);

pub mod ast;
mod builtin;
mod builtin_arity;
mod builtin_function;
mod builtin_function_payload;
mod completion;
mod config;
mod context;
mod decimal;
mod environment;
mod error;
mod evaluation;
mod evaluator;
mod frame;
mod function;
mod lexer;
mod number;
mod parser;
mod source;
mod span;
mod user_function;
mod value;
