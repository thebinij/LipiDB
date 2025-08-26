use super::query::Identifier;
use nom::{
    branch::alt,
    bytes::complete::{is_not, tag},
    character::complete::{alphanumeric1, char, multispace0, multispace1},
    combinator::{map, opt},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair, tuple},
    IResult,
};

pub enum ASTNode {
    SelectStatement {
        projection: Vec<Identifier>,
        table: Identifier,
    },
    DeleteStatement {
        table: Identifier,
        condition: Option<String>, // Optional WHERE condition
    },
    UpdateStatement {
        table: Identifier,
        assignments: Vec<(Identifier, String)>, // Column assignments: col = value
        condition: Option<String>,              // Optional WHERE condition
    },
    InsertStatement {
        table: Identifier,
        columns: Vec<String>,
        values: Vec<String>,
    },
}

pub struct Parser;

impl Parser {
    fn identifier(input: &str) -> IResult<&str, Identifier> {
        map(alphanumeric1, |s: &str| Identifier(s.to_string()))(input)
    }

    /// Parses a list of projections (e.g., `col1, col2`)
    fn projection_list(input: &str) -> IResult<&str, Vec<Identifier>> {
        separated_list0(
            delimited(multispace0, tag(","), multispace0), // Handle commas with spaces
            Parser::identifier,
        )(input)
    }

    fn select_statement(input: &str) -> IResult<&str, ASTNode> {
        let (input, _) = tag("SELECT")(input)?; // Parse SELECT keyword
        let (input, _) = multispace1(input)?; // Parse space after SELECT
        let (input, projection) = alt((
            map(tag("*"), |_| vec![Identifier("*".to_string())]), // Parse * for all columns
            Parser::projection_list,                              // Parse column list
        ))(input)?;
        let (input, _) = multispace1(input)?; // Parse space after projection
        let (input, _) = tag("FROM")(input)?; // Parse FROM keyword
        let (input, _) = multispace1(input)?; // Parse space after FROM
        let (input, table) = Parser::identifier(input)?; // Parse table name

        let (input, _condition) = opt(preceded(
            tuple((multispace1, tag("WHERE"), multispace1)),
            is_not(";"), // Capture everything until `;` or end
        ))(input)?;

        Ok((input, ASTNode::SelectStatement { projection, table }))
    }

    fn delete_statement(input: &str) -> IResult<&str, ASTNode> {
        let (input, _) = tag("DELETE")(input)?; // Match "DELETE"
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, _) = tag("FROM")(input)?; // Match "FROM"
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, table) = Parser::identifier(input)?; // Parse table name

        // Optional WHERE clause
        let (input, condition) = opt(preceded(
            tuple((multispace1, tag("WHERE"), multispace1)),
            is_not(";"), // Capture everything until `;` or end
        ))(input)?;

        Ok((
            input,
            ASTNode::DeleteStatement {
                table,
                condition: condition.map(|c| c.trim().to_string()),
            },
        ))
    }

    fn update_statement(input: &str) -> IResult<&str, ASTNode> {
        let (input, _) = tag("UPDATE")(input)?; // Match "UPDATE"
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, table) = Parser::identifier(input)?; // Parse table name
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, _) = tag("SET")(input)?; // Match "SET"
        let (input, _) = multispace1(input)?; // Match spaces

        // Parse column-value assignments: col = value
        let (input, assignments) = separated_list0(
            delimited(multispace0, tag(","), multispace0), // Handle commas
            separated_pair(
                Parser::identifier,
                delimited(multispace0, tag("="), multispace0),
                alt((
                    alphanumeric1, // Numeric or alphanumeric values
                    delimited(char('\''), is_not("'"), char('\'')), // Quoted strings
                )),
            ),
        )(input)?;

        // Optional WHERE clause
        let (input, condition) = opt(preceded(
            tuple((multispace1, tag("WHERE"), multispace1)),
            is_not(";"), // Capture everything until `;` or end
        ))(input)?;

        // Map assignments into a Vec<(Identifier, String)>
        let assignments = assignments
            .into_iter()
            .map(|(col, val)| (col, val.trim().to_string()))
            .collect();

        Ok((
            input,
            ASTNode::UpdateStatement {
                table,
                assignments,
                condition: condition.map(|c| c.trim().to_string()),
            },
        ))
    }

    fn insert_statement(input: &str) -> IResult<&str, ASTNode> {
        let (input, _) = tag("INSERT")(input)?; // Match "INSERT"
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, _) = tag("INTO")(input)?; // Match "INTO"
        let (input, _) = multispace1(input)?; // Match spaces
        let (input, table) = Parser::identifier(input)?; // Parse table name

        // Parse column list - use a different approach
        let (input, columns) = opt(delimited(
            char('('),
            separated_list0(
                delimited(multispace0, char(','), multispace0),
                map(alphanumeric1, |s: &str| Identifier(s.to_string())),
            ),
            char(')'),
        ))(input)?;

        // Match spaces before VALUES (can be 0 or more)
        let (input, _) = multispace0(input)?; // Match optional spaces
        let (input, _) = tag("VALUES")(input)?; // Match "VALUES"
        let (input, _) = multispace0(input)?; // Match optional spaces

        // Parse values - capture everything between parentheses and parse manually
        let (input, values_str) = delimited(
            char('('),
            is_not(")"),
            char(')'),
        )(input)?;

        // Split the values string by commas and clean up
        let values: Vec<String> = values_str
            .split(',')
            .map(|s| s.trim().trim_matches('\'').to_string())
            .collect();

        // Map columns into a list of strings
        let columns: Vec<String> = columns
            .unwrap_or_else(Vec::new)
            .into_iter()
            .map(|c| c.0)
            .collect();

        Ok((
            input,
            ASTNode::InsertStatement {
                table,
                columns,
                values,
            },
        ))
    }

    pub fn parse(input: &str) -> Result<ASTNode, String> {
        let select_parser = |input| Parser::select_statement(input);
        let delete_parser = |input| Parser::delete_statement(input);
        let update_parser = |input| Parser::update_statement(input);
        let insert_parser = |input| Parser::insert_statement(input);

        let mut parsers = alt((
            select_parser,
            delete_parser,
            update_parser,
            insert_parser,
        ));

        match parsers(input) {
            Ok((remaining, ast)) => {
                if remaining.trim().is_empty() {
                    Ok(ast)
                } else {
                    Err(format!("Unexpected input after query: '{}'", remaining))
                }
            }
            Err(nom::Err::Error(e)) | Err(nom::Err::Failure(e)) => {
                Err(format!("Parse error: {:?}", e))
            }
            Err(nom::Err::Incomplete(_)) => Err("Incomplete input".to_string()),
        }
    }
}
