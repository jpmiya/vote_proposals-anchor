use anchor_lang::prelude::*;

declare_id!("4mkW4GKCQURc4UqZ2j6Quo1h1d3HVTbVHyQspd3HVe36");

#[program]
pub mod vote_proposals_anchor {
    use super::*;

    /// inicializa el contrato establesiendo el owner
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let config = &mut ctx.accounts.config;
        config.owner = ctx.accounts.owner.key();
        config.proposal_count = 0;
        
        msg!("Sistema de votación inicializado por: {:?}", config.owner);
        Ok(())
    }

    /// crear propuestas (solo owner)
    pub fn create_proposal(ctx: Context<CreateProposal>, title: String) -> Result<()> {
        require!(title.len() > 0 && title.len() <= 200, VoteError::InvalidTitle);
        
        let config = &mut ctx.accounts.config;
        let proposal = &mut ctx.accounts.proposal;
        
        // asignar valores a la propuesta
        proposal.id = config.proposal_count;
        proposal.title = title.clone();
        proposal.vote_count = 0;
        
        // incrementar contador de propuestas
        config.proposal_count += 1;
        
        emit!(ProposalCreated {
            proposal_id: proposal.id,
            title,
            creator: ctx.accounts.owner.key(),
        });
        
        msg!("Propuesta #{} creada", proposal.id);
        Ok(())
    }

    pub fn vote(ctx: Context<Vote>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let vote_record = &mut ctx.accounts.vote_record;
        
        // marcar que el usuario ya voto
        vote_record.has_voted = true;
        vote_record.voter = ctx.accounts.voter.key();
        vote_record.proposal_id = proposal.id;
        
        proposal.vote_count += 1;
        
        emit!(VoteCast {
            proposal_id: proposal.id,
            voter: ctx.accounts.voter.key(),
            total_votes: proposal.vote_count,
        });
        
        msg!("Voto registrado para propuesta #{}", proposal.id);
        Ok(())
    }

    /// obtiene informacion de un propuesta
    pub fn get_proposal(ctx: Context<GetProposal>) -> Result<()> {
        let proposal = &ctx.accounts.proposal;
        
        msg!("Propuesta #{}: '{}' - Votos: {}", 
            proposal.id, 
            proposal.title, 
            proposal.vote_count
        );
        
        Ok(())
    }
}

// pdas

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Config::INIT_SPACE,
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    
    #[account(mut)]
    pub owner: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CreateProposal<'info> {
    #[account(
        mut,
        seeds = [b"config"],
        bump,
        has_one = owner @ VoteError::Unauthorized
    )]
    pub config: Account<'info, Config>,
    
    #[account(
        init,
        payer = owner,
        space = 8 + Proposal::INIT_SPACE,
        seeds = [b"proposal", config.proposal_count.to_le_bytes().as_ref()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
    
    #[account(mut)]
    pub owner: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(proposal_id: u32)]
pub struct Vote<'info> {
    #[account(
        seeds = [b"config"],
        bump
    )]
    pub config: Account<'info, Config>,
    
    #[account(
        mut,
        seeds = [b"proposal", proposal_id.to_le_bytes().as_ref()],
        bump,
        constraint = proposal.id == proposal_id @ VoteError::InvalidProposal
    )]
    pub proposal: Account<'info, Proposal>,
    
    #[account(
        init,
        payer = voter,
        space = 8 + VoteRecord::INIT_SPACE,
        seeds = [b"vote_record", proposal_id.to_le_bytes().as_ref(), voter.key().as_ref()],
        bump
    )]
    pub vote_record: Account<'info, VoteRecord>,
    
    #[account(mut)]
    pub voter: Signer<'info>,
    
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(proposal_id: u32)]
pub struct GetProposal<'info> {
    #[account(
        seeds = [b"proposal", proposal_id.to_le_bytes().as_ref()],
        bump
    )]
    pub proposal: Account<'info, Proposal>,
}


#[account]
#[derive(InitSpace)]
pub struct Config {
    pub owner: Pubkey,
    pub proposal_count: u32,
}

#[account]
#[derive(InitSpace)]
pub struct Proposal {
    pub id: u32,
    #[max_len(200)]
    pub title: String,
    pub vote_count: u32,
}

#[account]
#[derive(InitSpace)]
pub struct VoteRecord {
    pub voter: Pubkey,
    pub proposal_id: u32,
    pub has_voted: bool,
}

//events

#[event]
pub struct ProposalCreated {
    pub proposal_id: u32,
    pub title: String,
    pub creator: Pubkey,
}

#[event]
pub struct VoteCast {
    pub proposal_id: u32,
    pub voter: Pubkey,
    pub total_votes: u32,
}

//errores

#[error_code]
pub enum VoteError {
    #[msg("No autorizado: solo el owner puede crear propuestas")]
    Unauthorized,
    
    #[msg("Propuesta invalida")]
    InvalidProposal,
    
    #[msg("Titulo invalido: debe tener entre 1 y 200 caracteres")]
    InvalidTitle,
    
    #[msg("Ya votaste en esta propuesta")]
    AlreadyVoted,
}
