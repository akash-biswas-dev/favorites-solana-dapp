use anchor_lang::prelude::*;

declare_id!("6U1AQMbWtfmKUBG5i3JQw1o3D3dqwTPzZbjfA3BzQwUQ");

pub const ANCHOR_DISCRIMINATOR_SIZE: usize = 8;

#[account]
#[derive(InitSpace)]
pub struct Favorites {
    number: u64,

    #[max_len(50)]
    color: String,

    #[max_len(5, 50)]
    hobbies: Vec<String>,
}

#[derive(Accounts)]
pub struct SetFavorites<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        init_if_needed,
        payer = user,
        space = ANCHOR_DISCRIMINATOR_SIZE + Favorites::INIT_SPACE,
        seeds = [b"favorites", user.key().as_ref()],
        bump
    )]
    pub favorites: Account<'info, Favorites>,

    pub system_program: Program<'info, System>,
}

#[program]
pub mod favorits {

    use super::*;

    pub fn set_favorites(
        ctx: Context<SetFavorites>,
        number: u64,
        color: String,
        hobbies: Vec<String>,
    ) -> Result<()> {
        msg!("The program id is {}", ctx.program_id);

        let user_public_key = ctx.accounts.user.key();

        msg!(
            "The user public key is {} favorit number is {}, color is {} and hobbies are {:?}",
            user_public_key,
            number,
            color,
            hobbies
        );

        ctx.accounts.favorites.set_inner(Favorites {
            number,
            color,
            hobbies,
        });

        Ok(())
    }
}
