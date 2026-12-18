//! Screen routes: patterns such as `thread/{id}` matched against the part of a screen id
//! after the app's own prefix.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RouteParams(BTreeMap<String, String>);

impl RouteParams {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}

#[derive(Clone, Debug)]
pub struct RoutePattern(Vec<Segment>);

#[derive(Clone, Debug)]
enum Segment {
    Literal(String),
    Param(String),
}

impl RoutePattern {
    pub fn parse(pattern: &str) -> Self {
        let segments = pattern
            .split('/')
            .map(|segment| match segment.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) {
                Some(name) => Segment::Param(name.to_string()),
                None => Segment::Literal(segment.to_string()),
            })
            .collect();
        RoutePattern(segments)
    }

    pub fn matches(&self, route: &str) -> Option<RouteParams> {
        let parts: Vec<&str> = route.split('/').collect();
        if parts.len() != self.0.len() {
            return None;
        }
        let mut params = BTreeMap::new();
        for (segment, part) in self.0.iter().zip(parts) {
            match segment {
                Segment::Literal(literal) if literal == part => {}
                Segment::Literal(_) => return None,
                Segment::Param(_) if part.is_empty() => return None,
                Segment::Param(name) => {
                    params.insert(name.clone(), part.to_string());
                }
            }
        }
        Some(RouteParams(params))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_literal_route_matches_only_itself() {
        let inbox = RoutePattern::parse("inbox");

        assert_eq!(inbox.matches("inbox"), Some(RouteParams::default()));
        assert_eq!(inbox.matches("inbox/2"), None);
        assert_eq!(inbox.matches("outbox"), None);
    }

    #[test]
    fn a_param_takes_one_non_empty_segment() {
        let thread = RoutePattern::parse("thread/{id}");

        assert_eq!(thread.matches("thread/42").unwrap().get("id"), Some("42"));
        assert_eq!(thread.matches("thread/"), None);
        assert_eq!(thread.matches("thread/4/2"), None);
        assert_eq!(thread.matches("inbox/42"), None);
    }
}
