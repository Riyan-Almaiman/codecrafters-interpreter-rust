use std::collections::HashMap;

use crate::expression::{Expression, Statement};

pub struct Resolver {
    pub scopes: Vec<HashMap<String, bool>>,
    pub locals: HashMap<usize, usize>,
    current_function: FunctionType,
}
#[derive(Debug, Clone)]
enum FunctionType {
    None,
    Function,
    Method,
    Class(Statement),
    Initializer,
}

impl Resolver {
    pub fn new() -> Self {
        Self {
            scopes: Vec::new(),
            locals: HashMap::new(),
            current_function: FunctionType::None,
        }
    }

    pub fn resolve_statement(&mut self, stmt: &Statement) {
        self.resolve_statement_internal(stmt);
    }
    fn resolve_statement_internal(&mut self, stmt: &Statement) {
        match stmt {
            Statement::For {
                initializer,
                condition,
                increment,
                body,
            } => {
                self.begin_scope();

                if let Some(init) = initializer {
                    self.resolve_statement_internal(init);
                }

                if let Some(cond) = condition {
                    self.resolve_expression(cond);
                }

                if let Some(inc) = increment {
                    self.resolve_expression(inc);
                }

                self.resolve_statement_internal(body);

                self.end_scope();
            }
            Statement::Var { name, initializer } => {
                self.declare(&name.lexeme);
                if let Some(init) = initializer {
                    self.resolve_expression(init);
                }
                self.define(&name.lexeme);
            }

            Statement::Block(statements) => {
                self.begin_scope();
                for stmt in statements {
                    self.resolve_statement(stmt);
                }
                self.end_scope();
            }

            Statement::Function { name, params, body } => {
                let enclosing_function = self.current_function.clone();

                match enclosing_function {
                    FunctionType::Class(_) | FunctionType::Method => {
                        if name.lexeme == "init" {
                            self.current_function = FunctionType::Initializer;
                        } else {
                            self.current_function = FunctionType::Method;
                        }
                    }
                    _ => {
                        self.current_function = FunctionType::Function;
                    }
                }
                self.declare(&name.lexeme);
                self.define(&name.lexeme);

                self.begin_scope();
                for param in params {
                    self.declare(&param.lexeme);
                    self.define(&param.lexeme);
                }

                for stmt in body {
                    self.resolve_statement(stmt);
                }

                self.end_scope();
                self.current_function = enclosing_function;
            }
            Statement::Expression(expr) => {
                self.resolve_expression(expr);
            }

            Statement::Print(expr) => {
                self.resolve_expression(expr);
            }

            Statement::Return { value, keyword } => {
                if matches!(self.current_function, FunctionType::None) {
                    eprintln!(
                        "[line {}] Error at 'return': Can't return from top-level code.",
                        keyword.line
                    );
                    std::process::exit(65);
                }
                if matches!(self.current_function, FunctionType::Initializer) && !value.is_none() {
                    eprintln!(
                        "[line {}] Error at 'return': Can't return a value from an initializer.",
                        keyword.line
                    );
                    std::process::exit(65);
                }
                if let Some(v) = value {
                    self.resolve_expression(v);
                }
            }

            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.resolve_expression(condition);
                self.resolve_statement_internal(then_branch);
                if let Some(e) = else_branch {
                    self.resolve_statement_internal(e);
                }
            }

            Statement::While { condition, body } => {
                self.resolve_expression(condition);
                self.resolve_statement_internal(body);
            }
            Statement::Class {
                name,
                body,
                parameters,
                inherits,
            } => {
                                self.current_function = FunctionType::Class(Statement::Class {
                    name: name.clone(),
                    body: body.clone(),
                    parameters: parameters.clone(),
                    inherits: inherits.clone(),
                });

                self.declare(&name.lexeme);
                self.define(&name.lexeme);
                if inherits.is_some() {
                    self.begin_scope();
                    self.scopes
                        .last_mut()
                        .unwrap()
                        .insert("super".to_string(), true);
                }
                self.begin_scope();

                self.scopes
                    .last_mut()
                    .unwrap()
                    .insert("this".to_string(), true);

                let enclosing = self.current_function.clone();
                for stmt in body {
                    if let Statement::Function { .. } = stmt {
                        self.current_function = FunctionType::Method;
                        self.resolve_statement(stmt);
                    }
                }

                self.current_function = enclosing;

                self.end_scope();
                if inherits.is_some() {
                    self.end_scope();
                }
            }
        }
    }
    fn resolve_expression(&mut self, expr: &Expression) {
        match expr {
            Expression::Variable { token, id } => {
                if let Some(scope) = self.scopes.last() {
                    if scope.get(&token.lexeme) == Some(&false) {
                        eprintln!(
                            "[line {}] Error at '{}': Can't read local variable in its own initializer.",
                            token.line, token.lexeme
                        );
                        std::process::exit(65);
                    }
                }
                self.resolve_local(*id, &token.lexeme);
            }
            Expression::This { keyword, id } => {
                if !matches!(
                    self.current_function,
                    FunctionType::Class(_) | FunctionType::Method | FunctionType::Initializer
                ) {
                    eprintln!(
                        "[line {}] Error at 'this': Can't use 'this' outside of a class.",
                        keyword.line
                    );
                    std::process::exit(65);
                }

                self.resolve_local(*id, "this");
            }
            Expression::Super { method, id } => {
                match &self.current_function {
                    FunctionType::Method | FunctionType::Initializer => {}
                    FunctionType::Class(class) => {
                        match class {
                            Statement::Class { inherits, .. } => {
                                if inherits.is_none() {
                                    eprintln!(
                                        "[line {}] Error at 'super': Can't use 'super' in a class with no superclass.",
                                        method.line
                                    );
                                    std::process::exit(65);
                                }
                            }
                             _ => {
                                eprintln!(
                                    "[line {}] Error at 'super': Can't use 'super' outside of a class.",
                                    method.line
                                );
                                std::process::exit(65);
                            }
                            _ => {
                                eprintln!(
                                    "[line {}] Error at 'super': Can't use 'super' in a class with no superclass.",
                                    method.line
                                );
                                std::process::exit(65);
                            }
                        }
                    }
                    _ => {
                        eprintln!(
                            "[line {}] Error at 'super': Can't use 'super' outside of a class.",
                            method.line
                        );
                        std::process::exit(65);
                    }
                }
                if !matches!(
                    self.current_function,
                    FunctionType::Class(_) | FunctionType::Method | FunctionType::Initializer
                ) {
                    eprintln!(
                        "[line {}] Error at 'super': Can't use 'super' in a class with no superclass.",
                        method.line
                    );
                    std::process::exit(65);
                }

                self.resolve_local(*id, "super");
            }
            Expression::Get { object, .. } => {
                self.resolve_expression(object);
            }

            Expression::Set { object, value, .. } => {
                self.resolve_expression(object);
                self.resolve_expression(value);
            }
            Expression::Assignment { name, value, id } => {
                self.resolve_expression(value);
                self.resolve_local(*id, &name.lexeme);
            }

            Expression::Binary(b) => {
                self.resolve_expression(&b.left);
                self.resolve_expression(&b.right);
            }

            Expression::Call {
                caller, arguments, ..
            } => {
                self.resolve_expression(caller);
                for arg in arguments {
                    self.resolve_expression(arg);
                }
            }

            _ => {}
        }
    }
    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }
    fn declare(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(name) {
                eprintln!("Error: Already a variable with this name in this scope.");
                std::process::exit(65);
            }
            scope.insert(name.to_string(), false);
        }
    }

    fn define(&mut self, name: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), true);
        }
    }
    fn resolve_local(&mut self, expr_id: usize, name: &str) {
        for (i, scope) in self.scopes.iter().rev().enumerate() {
            if scope.contains_key(name) {
                self.locals.insert(expr_id, i);
                return;
            }
        }
    }
}
