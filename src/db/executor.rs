use std::collections::HashMap;

use super::{parser::ASTNode, query::Identifier, schema::Row, storage_engine::FileSystem};

pub struct QueryExecutor<'a> {
    filesystem: &'a mut FileSystem,
}

impl<'a> QueryExecutor<'a> {
    pub fn new(filesystem: &'a mut FileSystem) -> Self {
        QueryExecutor { filesystem }
    }

    pub fn execute(&mut self, query: ASTNode) -> Result<Vec<Row>, ExecutionError> {
        match query {
            ASTNode::SelectStatement { projection, table } => {
                Ok(self.execute_select(projection, table)?)
            }
            ASTNode::DeleteStatement { table, condition } => {
                self.execute_delete(table, condition)?;
                Ok(vec![]) // Return empty result for DELETE
            }
            ASTNode::InsertStatement {
                table,
                columns,
                values,
            } => {
                self.execute_insert(table, columns, values)?;
                Ok(vec![]) // Return empty result for INSERT
            }
            ASTNode::UpdateStatement {
                table,
                assignments,
                condition,
            } => {
                Ok(self.execute_update(table, assignments, condition)?)
            }
        }
    }

    fn execute_select(
        &self,
        projection: Vec<Identifier>,
        table: Identifier,
    ) -> Result<Vec<Row>, ExecutionError> {
        let table = self
            .filesystem
            .storage_engine
            .tables
            .get(&table.0)
            .ok_or(ExecutionError::TableNotFound)?;
        
        let mut result = Vec::new();

        for row in table.rows.values() {
            let mut row_data = HashMap::new();
            for column in &projection {
                if column.0 == "*" {
                    // Handle SELECT * case
                    for (col, val) in &row.data {
                        row_data.insert(col.clone(), val.clone());
                    }
                } else {
                    row_data.insert(
                        column.0.clone(),
                        row.data.get(&column.0).cloned().unwrap_or_default(),
                    );
                }
            }
            result.push(Row { data: row_data });
        }
        Ok(result)
    }

    fn execute_update(
        &mut self,
        table: Identifier,
        assignments: Vec<(Identifier, String)>,
        condition: Option<String>,
    ) -> Result<Vec<Row>, ExecutionError> {
        let mut updates = HashMap::new();
        for (col, val) in assignments {
            updates.insert(col.0, val);
        }

        let condition_fn = if let Some(cond) = condition {
            self.parse_condition(&cond)?
        } else {
            Box::new(|_: &Row| true)
        };

        self.filesystem.update_rows(&table.0, updates, condition_fn)
            .map_err(|e| ExecutionError::ExecutionFailed(e))
    }

    fn execute_insert(
        &mut self,
        table: Identifier,
        columns: Vec<String>,
        values: Vec<String>,
    ) -> Result<(), ExecutionError> {
        if columns.len() != values.len() {
            return Err(ExecutionError::InvalidQuery("Column count doesn't match value count".to_string()));
        }

        let mut row_data = HashMap::new();
        for (col, val) in columns.into_iter().zip(values.into_iter()) {
            row_data.insert(col, val);
        }

        let row = Row { data: row_data };
        self.filesystem.insert_row(&table.0, row)
            .map_err(|e| ExecutionError::ExecutionFailed(e.to_string()))
    }

    fn execute_delete(
        &mut self,
        table: Identifier,
        condition: Option<String>,
    ) -> Result<(), ExecutionError> {
        let condition_fn = if let Some(cond) = condition {
            self.parse_condition(&cond)?
        } else {
            Box::new(|_: &Row| true)
        };

        self.filesystem.delete_rows(&table.0, condition_fn);
        Ok(())
    }

    fn parse_condition(&self, condition: &str) -> Result<Box<dyn Fn(&Row) -> bool + 'static>, ExecutionError> {
        // Simple condition parser for basic comparisons
        let parts: Vec<&str> = condition.split_whitespace().collect();
        if parts.len() != 3 {
            return Err(ExecutionError::InvalidQuery("Invalid condition format".to_string()));
        }

        let column = parts[0].to_string();
        let operator = parts[1].to_string();
        let value = parts[2].trim_matches('\'').to_string();

        let condition_fn = move |row: &Row| {
            if let Some(row_value) = row.data.get(&column) {
                match operator.as_str() {
                    "=" => row_value == &value,
                    ">" => {
                        row_value.parse::<i32>().unwrap_or(0) > value.parse::<i32>().unwrap_or(0)
                    }
                    "<" => {
                        row_value.parse::<i32>().unwrap_or(0) < value.parse::<i32>().unwrap_or(0)
                    }
                    _ => false,
                }
            } else {
                false
            }
        };

        Ok(Box::new(condition_fn))
    }
}

#[derive(Debug)]
pub enum ExecutionError {
    TableNotFound,
    InvalidQuery(String),
    ExecutionFailed(String),
}