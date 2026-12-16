use multitag::Tag;

fn main() {
    // Empty `Tag`s of different formats
    let tags = [
        Tag::new_empty_id3(),
        Tag::new_empty_flac(),
        Tag::new_empty_mp4(),
        Tag::new_empty_opus(),
    ];
    // Test value for a comment
    let value = "comment value";
    for mut tag in tags {
        assert!(tag.get_comments().is_empty());

        tag.add_comment(value.to_string());
        // Ensure retrieved value is present and same as the one inserted
        assert!(tag
            .get_comments()
            .pop()
            .is_some_and(|comment| comment.0 == value));

        tag.remove_comments();
        assert!(tag.get_comments().is_empty());
    }
}
