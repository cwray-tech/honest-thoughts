use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel_fortify::{Features, PasskeyAuthenticatable, TwoFactorAuthenticatable, ensure_two_factor_state_is_valid};
use serde_json::{Value, json};

use crate::models::User;

pub async fn edit(Authenticated(mut user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    ensure_two_factor_state_is_valid(&request, &mut user).await?;

    let passkeys: Vec<_> = user
        .passkeys()
        .await?
        .iter()
        .rev()
        .map(|passkey| {
            json!({
                "id": passkey.id,
                "name": passkey.name,
                "authenticator": passkey.authenticator(),
                "created_at_diff": passkey.created_at.map(|date| date.for_humans().to_string()),
                "last_used_at_diff": passkey.last_used_at.map(|date| date.for_humans().to_string()),
            })
        })
        .collect();

    Ok(inertia::render(
        "settings/Security",
        props! {
            canManageTwoFactor => Features::can_manage_two_factor_authentication(),
            canManagePasskeys => Features::can_manage_passkeys(),
            passkeys,
            passwordRules => crate::providers::PASSWORD_RULES,
            twoFactorEnabled => user.has_enabled_two_factor_authentication(),
            requiresConfirmation => true,
        },
    ))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePassword {
    #[validate(required, current_password)]
    #[allow(dead_code, reason = "the rule above checks it")]
    current_password: Password,
    #[validate(required, password, confirmed)]
    password: Password,
}

/// Changes the password, which also logs the user out everywhere else.
pub async fn update(auth: Auth<User>, Valid(input): Valid<UpdatePassword>) -> laravel::Result<Redirect> {
    auth.update_password(&input.password).await?;
    inertia::flash("toast", json!({ "type": "success", "message": "Password updated." }))?;

    Ok(Redirect::back())
}

/// Tells password managers where passkeys are added and managed.
pub async fn passkey_endpoints() -> laravel::Result<Json<Value>> {
    let page = route!(self::edit)?.to_string();

    Ok(Json(json!({ "enroll": page, "manage": page })))
}
