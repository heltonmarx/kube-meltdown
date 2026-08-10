/// Domain error in command parsing.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("unknown resource: {0}")]
    UnknownResource(String),
    #[error("unknown verb: {0}")]
    UnknownVerb(String),
    #[error("invalid arguments: {0}")]
    InvalidArgs(String),
}

/// `kubectl`-style commands supported by the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    GetPods,
    GetNodes,
    GetHpas,
    GetPvcs,
    DescribePod(String),
    DescribeNode(String),
    DescribeHpa(String),
    DescribePvc(String),
    DeletePod(String),
    DeletePvc(String),
    RolloutRestartDeployment(String),
    ScaleDeployment { name: String, replicas: u32 },
    EditDeployment(String),
    Help,
    Quit,
}

/// Converts the player's typed text into a `Command`.
///
/// Follows real `kubectl` syntax: `<verb> <resource> [name]`.
pub fn parse(input: &str) -> Result<Command, ParseError> {
    let mut tokens = input.split_whitespace().map(str::to_lowercase);

    let verb = tokens.next();

    match verb.as_deref() {
        Some("get") => {
            let resource = next_resource(&mut tokens)?;
            match resource.as_str() {
                "pods" => Ok(Command::GetPods),
                "nodes" => Ok(Command::GetNodes),
                "hpa" | "hpas" => Ok(Command::GetHpas),
                "pvc" | "pvcs" => Ok(Command::GetPvcs),
                other => Err(ParseError::UnknownResource(other.to_string())),
            }
        }
        Some("describe") => {
            let resource = next_resource(&mut tokens)?;
            let target = next_name(&mut tokens)?;
            match resource.as_str() {
                "pod" => Ok(Command::DescribePod(target)),
                "node" => Ok(Command::DescribeNode(target)),
                "hpa" => Ok(Command::DescribeHpa(target)),
                "pvc" => Ok(Command::DescribePvc(target)),
                other => Err(ParseError::UnknownResource(other.to_string())),
            }
        }
        Some("delete") => {
            let resource = next_resource(&mut tokens)?;
            let target = next_name(&mut tokens)?;
            match resource.as_str() {
                "pod" => Ok(Command::DeletePod(target)),
                "pvc" => Ok(Command::DeletePvc(target)),
                other => Err(ParseError::UnknownResource(other.to_string())),
            }
        }
        Some("rollout") => {
            let sub = tokens
                .next()
                .ok_or_else(|| ParseError::InvalidArgs("expected restart".to_string()))?;
            if sub != "restart" {
                return Err(ParseError::InvalidArgs(
                    "expected 'rollout restart'".to_string(),
                ));
            }
            let resource = next_resource(&mut tokens)?;
            let target = next_name(&mut tokens)?;
            match resource.as_str() {
                "deployment" => Ok(Command::RolloutRestartDeployment(target)),
                other => Err(ParseError::UnknownResource(other.to_string())),
            }
        }
        Some("scale") => {
            let resource = next_resource(&mut tokens)?;
            let target = next_name(&mut tokens)?;
            if resource != "deployment" {
                return Err(ParseError::UnknownResource(resource));
            }
            let replicas = parse_replicas(&mut tokens)?;
            Ok(Command::ScaleDeployment {
                name: target,
                replicas,
            })
        }
        Some("edit") => {
            let resource = next_resource(&mut tokens)?;
            let target = next_name(&mut tokens)?;
            match resource.as_str() {
                "deployment" => Ok(Command::EditDeployment(target)),
                other => Err(ParseError::UnknownResource(other.to_string())),
            }
        }
        Some("help") => Ok(Command::Help),
        Some("quit") | Some("exit") | Some("q") => Ok(Command::Quit),
        Some(other) => Err(ParseError::UnknownVerb(other.to_string())),
        None => Err(ParseError::InvalidArgs("empty command".to_string())),
    }
}

/// Reads the next token as a resource name.
fn next_resource(tokens: &mut impl Iterator<Item = String>) -> Result<String, ParseError> {
    tokens
        .next()
        .ok_or_else(|| ParseError::InvalidArgs("expected a resource".to_string()))
}

/// Reads the next token as a command argument (e.g. an object name).
fn next_name(tokens: &mut impl Iterator<Item = String>) -> Result<String, ParseError> {
    tokens
        .next()
        .ok_or_else(|| ParseError::InvalidArgs("expected a name".to_string()))
}

/// Parses `--replicas=N` from the remaining tokens.
fn parse_replicas(tokens: &mut impl Iterator<Item = String>) -> Result<u32, ParseError> {
    let arg = tokens.next().unwrap_or_default();
    let value = arg.strip_prefix("--replicas=").unwrap_or("");
    value.parse::<u32>().map_err(|_| {
        ParseError::InvalidArgs(
            "expected '--replicas=<int>+ (e.g. scale deployment web --replicas=5)".to_string(),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_get_pods() {
        assert_eq!(parse("get pods"), Ok(Command::GetPods));
        assert_eq!(parse("  GET  PODS  "), Ok(Command::GetPods));
    }

    #[test]
    fn parses_get_nodes() {
        assert_eq!(parse("get nodes"), Ok(Command::GetNodes));
    }

    #[test]
    fn parses_describe_pod() {
        assert_eq!(
            parse("describe pod web-abcd"),
            Ok(Command::DescribePod("web-abcd".to_string()))
        );
    }

    #[test]
    fn parses_delete_pod() {
        assert_eq!(
            parse("delete pod web-abcd"),
            Ok(Command::DeletePod("web-abcd".to_string()))
        );
    }

    #[test]
    fn parses_rollout_restart() {
        assert_eq!(
            parse("rollout restart deployment web"),
            Ok(Command::RolloutRestartDeployment("web".to_string()))
        );
    }

    #[test]
    fn rejects_unknown_resource() {
        assert!(matches!(
            parse("get services"),
            Err(ParseError::UnknownResource(_))
        ));
    }

    #[test]
    fn rejects_unknown_verb() {
        assert!(matches!(
            parse("explode pods"),
            Err(ParseError::UnknownVerb(_))
        ));
    }

    #[test]
    fn rejects_empty_command() {
        assert!(matches!(parse(""), Err(ParseError::InvalidArgs(_))));
    }

    #[test]
    fn rejects_missing_resource() {
        assert!(matches!(parse("get"), Err(ParseError::InvalidArgs(_))));
    }

    #[test]
    fn rejects_rollout_without_restart() {
        assert!(matches!(
            parse("rollout pause deployment web"),
            Err(ParseError::InvalidArgs(_))
        ));
    }

    #[test]
    fn parses_help_and_quit() {
        assert_eq!(parse("help"), Ok(Command::Help));
        assert_eq!(parse("quit"), Ok(Command::Quit));
    }

    #[test]
    fn parses_hpa_and_pvc_commands() {
        assert_eq!(parse("get hpa"), Ok(Command::GetHpas));
        assert_eq!(parse("get hpas"), Ok(Command::GetHpas));
        assert_eq!(parse("get pvcs"), Ok(Command::GetPvcs));
        assert_eq!(
            parse("describe hpa web"),
            Ok(Command::DescribeHpa("web".to_string()))
        );
        assert_eq!(
            parse("describe pvc data-db"),
            Ok(Command::DescribePvc("data-db".to_string()))
        );
    }

    #[test]
    fn parses_delete_pvc() {
        assert_eq!(
            parse("delete pvc data-db"),
            Ok(Command::DeletePvc("data-db".to_string()))
        );
    }

    #[test]
    fn parses_scale_deployment() {
        assert_eq!(
            parse("scale deployment web --replicas=5"),
            Ok(Command::ScaleDeployment {
                name: "web".to_string(),
                replicas: 5
            })
        );
    }

    #[test]
    fn parses_edit_deployment() {
        assert_eq!(
            parse("edit deployment web"),
            Ok(Command::EditDeployment("web".to_string()))
        );
    }

    #[test]
    fn rejects_bad_replicas() {
        assert!(matches!(
            parse("scale deployment web --replicas=abc"),
            Err(ParseError::InvalidArgs(_))
        ));
    }

    #[test]
    fn parses_describe_node() {
        assert_eq!(
            parse("describe node node-a"),
            Ok(Command::DescribeNode("node-a".to_string()))
        );
    }
}
