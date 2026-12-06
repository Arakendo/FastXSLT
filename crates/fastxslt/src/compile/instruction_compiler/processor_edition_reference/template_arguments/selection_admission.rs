//! Private selected dispatch eligibility; shared `XPath` owns semantics.
use super::super::{is_ascii_ncname, rooted_named_child_path};

pub(super) fn refuses(select: &str) -> bool {
    !matches!(
        select,
        "*" | "@*"
            | "attribute::*"
            | "//*"
            | "//ancestor::*"
            | "node()"
            | "ancestor-or-self::node()"
            | "text()"
            | "comment()"
            | "./comment()"
            | ".//comment()"
            | ".//text()"
            | "./processing-instruction()"
            | "processing-instruction()"
            | "@*/self::node()"
            | "@*/."
            | "@*/descendant-or-self::node()"
            | "@*/child::*"
            | "@*/descendant::node()"
            | "@*/preceding-sibling::node()"
            | "@*/following-sibling::*"
            | "@*/following::*"
            | "@*/following::comment()"
            | "@*/following::text()"
            | "@*/following::processing-instruction()"
            | "@*/preceding::*"
            | "@*/parent::*"
            | "@*/ancestor::*"
            | "@*/ancestor-or-self::*"
            | "../.."
            | "."
            | ".."
            | "child::*/child::*"
            | "child::*/descendant::*"
            | "descendant::*/child::*"
            | "self::text()"
            | "self::comment()"
            | "self::processing-instruction()"
            | "preceding-sibling::*/following-sibling::*"
            | "following-sibling::*/preceding-sibling::*"
    ) && !select.strip_prefix("..//").is_some_and(is_ascii_ncname)
        && !select.strip_prefix(".//").is_some_and(is_ascii_ncname)
        && !select.strip_prefix("../@").is_some_and(is_ascii_ncname)
        && !explicit_relative_pi_target(select)
        && !direct_named_attribute(select)
        && !rooted_named_child_path(select)
        && !rooted_descendant_attribute(select)
        && !kind_selection_union(select)
        && !indexed_attribute(select)
        && !super::super::value_admission::dispatch_child_attribute_equality(select)
        && !self_named_existence(select)
        && !(select.len() <= 4096
            && select.split_once("/@").is_some_and(|(child, attribute)| {
                is_ascii_ncname(child) && is_ascii_ncname(attribute)
            }))
        && !named_child_composition(select)
        && !sibling_union(select)
        && !named_self_union(select)
        && !named_child_path_union(select)
        && !named_ancestral_union(select)
        && !named_forward_union(select)
        && !named_sibling_union(select)
        && !named_root_descendant_selection(select)
        && !preceding_parent_following(select)
        && !following_parent_child(select)
        && !indexed_sibling_chain(select)
        && !indexed_sibling_composition(select)
        && !indexed_wildcard_axis(select)
        && !select
            .strip_prefix("child::")
            .is_some_and(|test| test == "*" || is_ascii_ncname(test))
        && ![
            "descendant::",
            "descendant-or-self::",
            "self::",
            "parent::",
            "following-sibling::",
            "preceding-sibling::",
            "ancestor::",
            "ancestor-or-self::",
            "following::",
            "preceding::",
        ]
        .iter()
        .any(|axis| {
            select
                .strip_prefix(axis)
                .is_some_and(|test| test == "*" || is_ascii_ncname(test))
        })
        && !select
            .strip_suffix("/*")
            .unwrap_or(select)
            .split('/')
            .all(is_ascii_ncname)
}

// Admission only: axis proximity and resulting order remain in shared XPath.
fn indexed_wildcard_axis(select: &str) -> bool {
    let Some((axis, position)) = select.split_once("::*[") else {
        return false;
    };
    let Some(position) = position.strip_suffix(']') else {
        return false;
    };
    matches!(
        axis,
        "child"
            | "descendant"
            | "descendant-or-self"
            | "self"
            | "parent"
            | "following-sibling"
            | "preceding-sibling"
            | "ancestor"
            | "ancestor-or-self"
            | "following"
            | "preceding"
    ) && !position.is_empty()
        && position.bytes().all(|b| b.is_ascii_digit())
        && position.parse::<u32>().is_ok()
}

fn named_child_composition(select: &str) -> bool {
    select.split_once('/').is_some_and(|(name, tail)| {
        is_ascii_ncname(name)
            && matches!(
                tail,
                "child::*" | "descendant::*" | "/child::*" | "/descendant::*" | "/*"
            )
    })
}

fn self_named_existence(select: &str) -> bool {
    select
        .strip_prefix("self::*[")
        .and_then(|predicate| predicate.strip_suffix(']'))
        .is_some_and(|predicate| is_ascii_ncname(predicate.strip_prefix('@').unwrap_or(predicate)))
}

fn indexed_sibling_composition(select: &str) -> bool {
    select.split_once('/').is_some_and(|(first, second)| {
        let opposite = if first.starts_with("preceding-sibling::") {
            "following-sibling"
        } else if first.starts_with("following-sibling::") {
            "preceding-sibling"
        } else {
            return false;
        };
        indexed_wildcard_axis(first)
            && (second.strip_prefix(opposite) == Some("::*")
                || (second
                    .strip_prefix(opposite)
                    .is_some_and(|tail| tail.starts_with("::*["))
                    && indexed_wildcard_axis(second)))
    })
}

fn sibling_union(select: &str) -> bool {
    select.split_once('|').is_some_and(|(left, right)| {
        [left, right]
            .iter()
            .all(|part| matches!(part.trim(), "preceding-sibling::*" | "following-sibling::*"))
    })
}

fn indexed_sibling_chain(select: &str) -> bool {
    let steps = select.split('/');
    (3..=8).contains(&steps.clone().count())
        && steps.into_iter().all(|step| {
            (step.starts_with("preceding-sibling::") || step.starts_with("following-sibling::"))
                && indexed_wildcard_axis(step)
        })
}

fn following_parent_child(select: &str) -> bool {
    let Some((first, position)) = select.split_once("/../*[") else {
        return false;
    };
    let Some(position) = position.strip_suffix(']') else {
        return false;
    };
    first.starts_with("following::*[")
        && indexed_wildcard_axis(first)
        && !position.is_empty()
        && position.bytes().all(|b| b.is_ascii_digit())
        && position.parse::<u32>().is_ok()
}

fn preceding_parent_following(select: &str) -> bool {
    select
        .strip_suffix("/../following::*")
        .is_some_and(|first| first.starts_with("preceding::*[") && indexed_wildcard_axis(first))
}

fn named_self_union(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let mut alternatives = expression.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            path.trim_matches([' ', '\t', '\r', '\n'])
                .strip_prefix("self::")
                .is_some_and(is_ascii_ncname)
        })
}

fn named_child_path_union(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let mut alternatives = select.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            let path = path.trim();
            let path = path.strip_prefix('/').unwrap_or(path);
            let mut steps = path.split('/');
            (1..=8).contains(&steps.clone().count()) && steps.all(is_ascii_ncname)
        })
}

fn named_ancestral_union(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let mut alternatives = select.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            let path = path.trim();
            path.strip_prefix("ancestor::")
                .or_else(|| path.strip_prefix("ancestor-or-self::"))
                .is_some_and(is_ascii_ncname)
        })
}

fn named_forward_union(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let mut alternatives = select.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            let path = path.trim();
            path.strip_prefix("child::")
                .or_else(|| path.strip_prefix("descendant::"))
                .or_else(|| path.strip_prefix("descendant-or-self::"))
                .is_some_and(is_ascii_ncname)
        })
}

fn named_sibling_union(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let mut alternatives = select.split('|');
    (2..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| {
            let path = path.trim();
            path.strip_prefix("preceding-sibling::")
                .or_else(|| path.strip_prefix("following-sibling::"))
                .is_some_and(is_ascii_ncname)
        })
}

fn named_root_descendant_selection(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let mut alternatives = select.split('|');
    (1..=8).contains(&alternatives.clone().count())
        && alternatives.all(|path| path.trim().strip_prefix("//").is_some_and(is_ascii_ncname))
}

fn direct_named_attribute(select: &str) -> bool {
    select.len() <= 4096
        && ["@", "attribute::"]
            .iter()
            .any(|prefix| select.strip_prefix(prefix).is_some_and(is_ascii_ncname))
}

fn rooted_descendant_attribute(select: &str) -> bool {
    select.len() <= 4096
        && select
            .strip_prefix("//@")
            .is_some_and(|name| name == "*" || is_ascii_ncname(name))
}

fn kind_selection_union(select: &str) -> bool {
    select.len() <= 4096
        && (2..=8).contains(&select.split('|').count())
        && select.split('|').all(|part| {
            matches!(
                part.trim(),
                "*" | "@*"
                    | "child::*"
                    | "attribute::*"
                    | "node()"
                    | "text()"
                    | "comment()"
                    | "processing-instruction()"
            )
        })
}

fn indexed_attribute(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    ["@*[", "attribute::*["].iter().any(|prefix| {
        select
            .strip_prefix(prefix)
            .and_then(|s| s.strip_suffix(']'))
            .is_some_and(|index| {
                !index.is_empty()
                    && index.bytes().all(|b| b.is_ascii_digit())
                    && index.parse::<u32>().is_ok()
            })
    })
}

// Eligibility only; target interpretation stays in the shared XPath compiler.
fn explicit_relative_pi_target(select: &str) -> bool {
    select.len() <= 4096
        && select
            .strip_prefix("./processing-instruction(")
            .and_then(|tail| tail.strip_suffix(')'))
            .and_then(super::xpath_string_literal)
            .is_some_and(|target| target == "*" || is_ascii_ncname(target))
}
