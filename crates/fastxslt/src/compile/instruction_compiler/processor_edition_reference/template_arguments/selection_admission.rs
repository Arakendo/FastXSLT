//! Private selected dispatch eligibility; shared `XPath` owns semantics.
use super::super::{is_ascii_ncname, rooted_named_child_path};

pub(super) fn select_only(
    document: &super::Document,
    element: super::NodeId,
    select: &str,
) -> bool {
    if matches!(
        select,
        "following-sibling::node()" | "..//text()" | "//text()"
    ) {
        return true;
    }
    if select.len() > 4096 || !select.is_ascii() {
        return false;
    }
    if let Some(name) = select.strip_prefix("//").and_then(|s| s.strip_suffix(":*")) {
        return super::super::bound_prefix(
            document,
            element,
            name.strip_prefix('@').unwrap_or(name),
        );
    }
    if select
        .strip_suffix("//text()")
        .and_then(|path| path.split_once('/'))
        .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
    {
        return true;
    }
    if select
        .strip_prefix('/')
        .is_some_and(super::super::value_admission::nested_child_attribute_iteration)
    {
        return true;
    }
    if let Some(index) = select
        .strip_prefix("./processing-instruction()[")
        .and_then(|s| s.strip_suffix(']'))
    {
        return index.bytes().all(|b| b.is_ascii_digit())
            && index.parse::<u32>().is_ok_and(|n| n > 0);
    }
    if select
        .strip_suffix("[1]")
        .and_then(|path| path.split_once('/'))
        .is_some_and(|(parent, child)| is_ascii_ncname(parent) && is_ascii_ncname(child))
    {
        return true;
    }
    if filtered_child_union(select)
        || attribute_relative_axis(select)
        || select.strip_suffix("/@*").is_some_and(is_ascii_ncname)
    {
        return true;
    }
    if select
        .strip_suffix("/ancestor-or-self::*")
        .is_some_and(rooted_named_child_path)
    {
        return true;
    }
    let Some(path) = select.strip_prefix("//") else {
        return select
            .strip_suffix(']')
            .and_then(|step| step.split_once('['))
            .is_some_and(|(name, predicates)| {
                is_ascii_ncname(name)
                    && match predicates.split_once("][") {
                        None => matches!(predicates, "last()" | "last()-1"),
                        Some((first, second)) => {
                            matches!(first, "1" | "last()" | "last()-1")
                                && matches!(second, "1" | "last()")
                        }
                    }
            });
    };
    if let Some(predicate) = path.strip_prefix("*[").and_then(|s| s.strip_suffix(']')) {
        return predicate.split_once('>').is_some_and(|(count, threshold)| {
            count.trim() == "count(./*/*)" && threshold.trim() == "0"
        });
    }
    super::super::selected_rooted_descendant_child_pattern(select)
        || path.strip_suffix("/*").is_some_and(is_ascii_ncname)
        || super::super::value_admission::descendant_child_presence(select)
}

fn filtered_child_union(select: &str) -> bool {
    if !select.contains('[') || !select.contains('|') {
        return false;
    }
    let Some(arms) = super::super::super::super::split_top_level_union(select) else {
        return false;
    };
    arms.len() == 2
        && arms.iter().all(|arm| {
            let Some((name, predicate)) = arm
                .trim()
                .strip_suffix(']')
                .and_then(|step| step.split_once('['))
            else {
                return false;
            };
            let predicate = if let Some(group) = predicate.strip_prefix('(') {
                let Some(comparison) = group
                    .strip_suffix(" and position()=1)")
                    .or_else(|| group.strip_suffix(" and position()=last())"))
                else {
                    return false;
                };
                if !comparison
                    .split_once('=')
                    .is_some_and(|(path, _)| path.contains("/@"))
                {
                    return false;
                }
                comparison
            } else {
                predicate
            };
            let Some((path, literal)) = predicate.split_once('=') else {
                return false;
            };
            is_ascii_ncname(name)
                && path.split_once("/@").map_or_else(
                    || is_ascii_ncname(path),
                    |(child, attribute)| is_ascii_ncname(child) && is_ascii_ncname(attribute),
                )
                && super::super::xpath_string_literal(literal).is_some()
        })
}

fn attribute_relative_axis(select: &str) -> bool {
    let Some((child, tail)) = select
        .strip_prefix("@*/ancestor::*/")
        .and_then(|s| s.split_once("/*["))
    else {
        return false;
    };
    let Some((index, terminal)) = tail.split_once("]/@*/") else {
        return false;
    };
    is_ascii_ncname(child)
        && index.bytes().all(|b| b.is_ascii_digit())
        && index.parse::<u32>().is_ok_and(|n| n > 0)
        && matches!(
            terminal.split_once("::"),
            Some((
                "preceding" | "following",
                "*" | "node()" | "text()" | "comment()" | "processing-instruction()"
            ))
        )
}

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

pub(super) fn grouped_sibling_outermost_last_child(select: &str) -> bool {
    select.len() <= 4096
        && select.is_ascii()
        && select
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(")/ancestor::*[last()]/*[last()]"))
            .is_some_and(sibling_union)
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

pub(super) fn rooted_first_children(select: &str) -> bool {
    if select.len() > 4096 || !select.contains("[1]") {
        return false;
    }
    let Some(path) = select.strip_prefix('/') else {
        return false;
    };
    let mut steps = path.split('/');
    steps.next().is_some_and(is_ascii_ncname)
        && (1..=7).contains(&steps.clone().count())
        && steps.all(|step| is_ascii_ncname(step.strip_suffix("[1]").unwrap_or(step)))
}

pub(super) fn child_pair_context_equals(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let Some((parent, tail)) = select.split_once('/') else {
        return false;
    };
    let Some((child, test)) = tail.strip_suffix(']').and_then(|s| s.split_once('[')) else {
        return false;
    };
    let Some((context, literal)) = test.split_once('=') else {
        return false;
    };
    let space = [' ', '\t', '\r', '\n'];
    is_ascii_ncname(parent)
        && is_ascii_ncname(child)
        && context.trim_matches(space) == "."
        && super::xpath_string_literal(literal.trim_matches(space)).is_some_and(|value| {
            value
                .chars()
                .all(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_'))
        })
}

pub(super) fn indexed_preceding_descendant_sibling(select: &str) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let Some((first, rest)) = select.split_once("/../") else {
        return false;
    };
    let Some((second, name)) = rest.split_once("/following-sibling::") else {
        return false;
    };
    first
        .strip_prefix("preceding::")
        .is_some_and(super::super::positive_wildcard_position)
        && second
            .strip_prefix("descendant::")
            .is_some_and(super::super::positive_wildcard_position)
        && is_ascii_ncname(name)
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
            let path = path
                .strip_prefix('/')
                .or_else(|| path.strip_prefix("./"))
                .unwrap_or(path);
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

pub(super) fn mode_descendant_pair(
    document: &super::Document,
    element: super::NodeId,
    select: &str,
) -> bool {
    if select.len() > 4096 {
        return false;
    }
    let Some((left, right)) = select.split_once('|') else {
        return false;
    };
    let (Some(left), Some(right)) = (
        left.trim().strip_prefix("//"),
        right.trim().strip_prefix("//"),
    ) else {
        return false;
    };
    let qualified = |name| super::super::bound_prefixed_qname(document, element, name);
    (is_ascii_ncname(left) && qualified(right)) || (qualified(left) && is_ascii_ncname(right))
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

pub(super) fn wildcard_axis_named_child(select: &str) -> bool {
    select.len() <= 4096
        && select.split_once('/').is_some_and(|(axis, name)| {
            matches!(
                axis,
                "self::*" | "child::*" | "descendant::*" | "descendant-or-self::*"
            ) && is_ascii_ncname(name)
        })
}

pub(super) fn mixed_path_union(select: &str) -> Option<Vec<&str>> {
    if select.len() > 4096 || !select.is_ascii() || !select.contains('|') {
        return None;
    }
    let arms = super::super::super::super::split_top_level_union(select)?;
    if !(2..=8).contains(&arms.len()) {
        return None;
    }
    if !select.contains("/@") {
        return descendant_union(&arms).then_some(arms);
    }
    let mut filtered = false;
    let mut attributes = false;
    for arm in &arms {
        let arm = arm.trim_matches([' ', '\t', '\r', '\n']);
        if is_ascii_ncname(arm) {
            continue;
        }
        if super::super::value_admission::child_attribute_equality(arm) {
            filtered = true;
            continue;
        }
        let (children, name) = arm.split_once("/@")?;
        let valid = match children.split_once('/') {
            None => is_ascii_ncname(children) && (name == "*" || is_ascii_ncname(name)),
            Some((parent, child)) => {
                is_ascii_ncname(parent) && is_ascii_ncname(child) && is_ascii_ncname(name)
            }
        };
        if !valid {
            return None;
        }
        attributes = true;
    }
    (filtered && attributes).then_some(arms)
}

fn descendant_union(arms: &[&str]) -> bool {
    let parent_step = arms.iter().any(|arm| arm.contains("/../"));
    let mut child_descendant = false;
    for arm in arms {
        let arm = arm.trim_matches([' ', '\t', '\r', '\n']);
        if let Some(name) = arm.strip_prefix("*//") {
            if !is_ascii_ncname(name) {
                return false;
            }
            child_descendant = true;
        } else if parent_step {
            if !parent_union_companion_path(arm) {
                return false;
            }
        } else if !is_ascii_ncname(arm.strip_prefix("//").unwrap_or(arm)) {
            return false;
        }
    }
    child_descendant
}

fn parent_union_companion_path(arm: &str) -> bool {
    if let Some(name) = arm.strip_suffix("//*") {
        return is_ascii_ncname(name);
    }
    let mut steps = arm.split('/');
    let (Some(first), Some(second), Some(last), None) =
        (steps.next(), steps.next(), steps.next(), steps.next())
    else {
        return false;
    };
    is_ascii_ncname(last)
        && if first.is_empty() {
            is_ascii_ncname(second)
        } else {
            is_ascii_ncname(first) && (second == ".." || is_ascii_ncname(second))
        }
}

pub(super) fn two_arm_dispatch_union(select: &str) -> Option<[&str; 2]> {
    if select.len() > 4096 {
        return None;
    }
    let (left, right) = select.split_once('|')?;
    let arms = [left, right].map(|arm| arm.trim_matches([' ', '\t', '\r', '\n']));
    if arms
        .iter()
        .all(|arm| arm.strip_prefix('@').is_some_and(is_ascii_ncname))
    {
        return Some(arms);
    }
    if sibling_ancestor_pair(arms[0], arms[1]) || sibling_ancestor_pair(arms[1], arms[0]) {
        return Some(arms);
    }
    let (["//@*", element] | [element, "//@*"]) = arms else {
        return None;
    };
    is_ascii_ncname(element.strip_prefix("//")?).then_some(arms)
}

fn sibling_ancestor_pair(descendant: &str, sibling: &str) -> bool {
    descendant
        .strip_prefix(".//")
        .and_then(|s| s.strip_suffix("/preceding-sibling::*"))
        .is_some_and(is_ascii_ncname)
        && sibling
            .strip_prefix("following-sibling::")
            .and_then(|s| s.strip_suffix("/ancestor-or-self::*[2]"))
            .is_some_and(is_ascii_ncname)
}

pub(super) fn ancestor_depth_grandparents(select: &str) -> bool {
    select.len() <= 128
        && select.is_ascii()
        && select
            .strip_prefix("//*[count(ancestor::*)")
            .and_then(|s| s.trim_start().strip_prefix(">="))
            .and_then(|s| s.strip_suffix("]/../parent::*"))
            .map(str::trim)
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()) && n.parse::<u8>().is_ok())
}

pub(super) fn branching_ancestor_children(select: &str) -> bool {
    select.len() <= 128
        && select.is_ascii()
        && select
            .strip_prefix("ancestor::*[count(child::*)")
            .and_then(|s| s.trim_start().strip_prefix('>'))
            .and_then(|s| s.strip_suffix("]/*[not(. = current()/ancestor-or-self::*)]"))
            .is_some_and(|s| s.trim() == "1")
}

pub(super) fn local_dispatch_union<'a>(
    select: &'a str,
    scope: super::super::StaticBindings<'_>,
) -> Option<[&'a str; 2]> {
    if select.len() > 4096 || !select.is_ascii() || !select.contains('$') || !select.contains('|') {
        return None;
    }
    let parts = super::super::super::super::split_top_level_union(select)?;
    let &[left, right] = parts.as_slice() else {
        return None;
    };
    let arms = [left, right].map(|arm| arm.trim_matches([' ', '\t', '\r', '\n']));
    let proven = |arm: &str| {
        arm.strip_prefix('$').is_some_and(|name| {
            scope.proven_slots.iter().any(|slot| {
                matches!(*slot, super::super::ProvenSlot::NamedDescendant { index }
                if scope.locals.get(index).is_some_and(|local| local == name))
            })
        })
    };
    let companion = |arm: &str| {
        arm.strip_prefix("child::").is_some_and(is_ascii_ncname)
            || super::selected_keys::literal_lookup(arm, super::LocalVersion::LegacyNormal)
    };
    (proven(arms[0]) && (proven(arms[1]) || companion(arms[1]))
        || companion(arms[0]) && proven(arms[1]))
    .then_some(arms)
}
