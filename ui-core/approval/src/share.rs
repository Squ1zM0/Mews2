//! The share-space approval card, exactly as captured live in c47.
//!
//! The request that produced the capture was a real share of the space
//! "Two Story House Framing Model" (slug `two-story-house-framing-model`).
//! The wording below is verbatim from the capture, not paraphrased:
//! the heading, the personal-information warning, and both detail rows.

use crate::{ApprovalDetail, ApprovalRequest};

/// The c47 request, verbatim: allow Cobalt to share the space
/// "Two Story House Framing Model".
pub fn two_story_house_share_request() -> ApprovalRequest {
    ApprovalRequest::new(
        "Allow Cobalt to share the space \u{201c}Two Story House Framing Model\u{201d}?",
        "This space may include your personal information, information from your chats, and photos or videos you shared. Review before sharing.",
    )
    .with_details(vec![
        ApprovalDetail::new("Space", "two-story-house-framing-model"),
        ApprovalDetail::new(
            "Visibility",
            "Anyone with the link can view unless you restrict access in sharing settings.",
        ),
    ])
}

/// Any share-space request, same shape as c47, with the space name and
/// slug filled in. The heading and detail rows follow the c47 wording.
pub fn share_space_request(space_name: &str, space_slug: &str) -> ApprovalRequest {
    ApprovalRequest::new(
        format!("Allow Cobalt to share the space \u{201c}{space_name}\u{201d}?"),
        "This space may include your personal information, information from your chats, and photos or videos you shared. Review before sharing.",
    )
    .with_details(vec![
        ApprovalDetail::new("Space", space_slug),
        ApprovalDetail::new(
            "Visibility",
            "Anyone with the link can view unless you restrict access in sharing settings.",
        ),
    ])
}
