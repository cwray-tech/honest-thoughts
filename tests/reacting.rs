use app::models::{Post, Reaction, ReactionType, User};
use laravel::model::create;
use laravel::testing::prelude::*;

fn reaction_to(post: &Post) -> String {
    format!("/posts/{}/reaction", post.id)
}

async fn reactions_to(post: &Post) -> laravel::Result<Vec<(i64, ReactionType)>> {
    let reactions = Reaction::query()
        .filter(Reaction::post_id.eq(post.id))
        .order_by(Reaction::id)
        .get()
        .await?;

    Ok(reactions
        .iter()
        .map(|reaction| (reaction.user_id, reaction.r#type))
        .collect())
}

#[laravel::test]
async fn a_reader_has_one_reaction_that_they_can_switch_and_remove(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;
    let other = User::factory().create().await?;
    create!(Reaction {
        post: &post,
        user: &other,
        r#type: ReactionType::Love
    })
    .await?;
    let others = (other.id, ReactionType::Love);

    for (chosen, expected) in [
        ("love", vec![others, (reader.id, ReactionType::Love)]),
        ("sad", vec![others, (reader.id, ReactionType::Sad)]),
        ("sad", vec![others]),
    ] {
        app.put(reaction_to(&post))
            .acting_as(&reader)
            .form([("type", chosen)])
            .await
            .assert_redirect();
        assert_eq!(reactions_to(&post).await?, expected);
    }

    Ok(())
}

#[laravel::test]
async fn unknown_and_missing_reactions_are_rejected(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let reader = User::factory().create().await?;

    for r#type in ["meh", ""] {
        app.put(reaction_to(&post))
            .from("/")
            .acting_as(&reader)
            .form([("type", r#type)])
            .await
            .assert_redirect_back_with_errors(&["type"]);
    }
    assert!(reactions_to(&post).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.put(reaction_to(&post))
        .form([("type", "love")])
        .await
        .assert_redirect_to("/login");
    assert!(reactions_to(&post).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn readers_cannot_react_to_stories_they_cannot_read(app: Application) -> laravel::Result<()> {
    let reader = User::factory().create().await?;
    let opted_in = User::factory().viewing_mature_content().create().await?;
    let mature = Post::factory().mature().create().await?;
    let draft = Post::factory().draft().create().await?;
    let hidden = Post::factory().hidden().create().await?;
    let mut deleted = Post::factory().create().await?;
    deleted.soft_delete().await?;

    for (user, post) in [(&reader, &mature), (&opted_in, &draft), (&opted_in, &hidden)] {
        app.put(reaction_to(post))
            .acting_as(user)
            .form([("type", "love")])
            .await
            .assert_forbidden();
    }
    app.put(reaction_to(&deleted))
        .acting_as(&opted_in)
        .form([("type", "love")])
        .await
        .assert_not_found();
    assert_eq!(Reaction::query().count().await?, 0);

    app.put(reaction_to(&mature))
        .acting_as(&opted_in)
        .form([("type", "love")])
        .await
        .assert_redirect();
    assert_eq!(reactions_to(&mature).await?.len(), 1);

    Ok(())
}

#[laravel::test]
async fn the_story_shows_counts_and_the_readers_own_reaction(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let post = create!(Post::factory() { author: &author }).await?;
    let story = format!("/@{}/{}", author.username, post.slug);

    for _ in 0..2 {
        let fan = User::factory().create().await?;
        create!(Reaction {
            post: &post,
            user: &fan,
            r#type: ReactionType::Love
        })
        .await?;
    }
    create!(Reaction {
        post: &post,
        user: &reader,
        r#type: ReactionType::Funny
    })
    .await?;

    app.get(&story)
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("reactions.counts.love", 2)
        .equals("reactions.counts.funny", 1)
        .equals("reactions.mine", "funny")
        .equals("canReact", true);
    app.get(&story)
        .await
        .assert_inertia()
        .equals("reactions.mine", None::<String>)
        .equals("canReact", false);

    Ok(())
}
