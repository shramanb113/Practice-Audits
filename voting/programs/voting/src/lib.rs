use anchor_lang::prelude::*;

declare_id!("5R9uwG6KfeLAhNm64AXGxeCSBUnfBJ9eXWrLev8npBKh");

#[program]
pub mod voting {
    use super::*;

    pub const MAX_CANDIDATES: u64 = 20;

    pub fn init_poll(
        ctx: Context<InitPoll>,
        poll_id: u64,
        start: i64,
        end: i64,
        name: String,
        description: String,
    ) -> Result<()> {
        require!(start < end, ErrorCode::InvalidTimeRange);

        // Even though macro does the job still it is better to throw a proper error message rather than waste CU
        require!(name.len() <= 32, ErrorCode::NameTooLong);
        require!(description.len() <= 280, ErrorCode::DescriptionTooLong);

        let poll = &mut ctx.accounts.poll;

        poll.poll_id = poll_id;
        poll.authority = ctx.accounts.authority.key();
        poll.name = name;
        poll.description = description;
        poll.start = start;
        poll.end = end;
        poll.candidate_count = 0;

        Ok(())
    }

    pub fn init_candidate(
        ctx: Context<InitCandidate>,
        name: String,
    ) -> Result<()> {
        let poll = &mut ctx.accounts.poll;

        // Only poll creator can add candidates
        require!(
            poll.authority == ctx.accounts.authority.key(),
            ErrorCode::Unauthorized
        );

        require!(
            poll.candidate_count < MAX_CANDIDATES,
            ErrorCode::MaxCandidatesReached
        );

        let normalized = normalize_name(&name);
        require!(normalized.len() <= 32, ErrorCode::NameTooLong);
        
        let candidate = &mut ctx.accounts.candidate;

        candidate.poll = poll.key();
        candidate.name = normalized;
        candidate.votes = 0;

        poll.candidate_count = poll
            .candidate_count
            .checked_add(1)
            .ok_or(ErrorCode::Overflow)?;

        Ok(())
    }

    pub fn vote(ctx: Context<Vote>) -> Result<()> {
        let poll = &ctx.accounts.poll;
        let candidate = &mut ctx.accounts.candidate;
        let voter = &mut ctx.accounts.voter;

        let now = Clock::get()?.unix_timestamp;

        require!(now >= poll.start, ErrorCode::VotingNotStarted);
        require!(now <= poll.end, ErrorCode::VotingEnded);

        // Ensure candidate belongs to poll
        require!(candidate.poll == poll.key(), ErrorCode::InvalidCandidate);

        // Prevent double voting
        require!(!voter.has_voted, ErrorCode::AlreadyVoted);

        voter.has_voted = true;

        candidate.votes = candidate
            .votes
            .checked_add(1)
            .ok_or(ErrorCode::Overflow)?;

        Ok(())
    }

   pub fn close_vote(ctx: Context<CloseVote>) -> Result<()> {
        let poll = &ctx.accounts.poll;
        let now = Clock::get()?.unix_timestamp;

        require!(now > poll.end, ErrorCode::VotingNotEnded);
        require!(ctx.accounts.voter.has_voted, ErrorCode::AlreadyVoted);

        Ok(())
    }
}



#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct InitPoll<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Poll::INIT_SPACE,
        seeds = [b"poll".as_ref(), &poll_id.to_le_bytes()],
        bump
    )]
    pub poll: Account<'info, Poll>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitCandidate<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority
    )]
    pub poll: Account<'info, Poll>,

    #[account(
        init,
        payer = authority,
        space = 8 + Candidate::INIT_SPACE,
        seeds = [b"candidate", poll.key().as_ref(), normalize_name(&name).as_bytes()],
        bump
    )]
    pub candidate: Account<'info, Candidate>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Vote<'info> {
    #[account(mut)]
    pub voter_signer: Signer<'info>,

    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        constraint = candidate.poll == poll.key()
    )]
    pub candidate: Account<'info, Candidate>,

    #[account(
        init,
        payer = voter_signer,
        space = 8 + Voter::INIT_SPACE,
        seeds = [b"voter", poll.key().as_ref(), voter_signer.key().as_ref()],
        bump
    )]
    pub voter: Account<'info, Voter>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CloseVote<'info> {
    #[account(mut)]
    pub voter_signer: Signer<'info>,

    pub poll: Account<'info, Poll>,

    #[account(
        mut,
        close = voter_signer,
        seeds = [b"voter", poll.key().as_ref(), voter_signer.key().as_ref()],
        bump
    )]
    pub voter: Account<'info, Voter>,
}

#[account]
#[derive(InitSpace)]
pub struct Poll {
    pub poll_id: u64,
    pub authority: Pubkey,

    #[max_len(32)]
    pub name: String,

    #[max_len(280)]
    pub description: String,

    pub start: i64,
    pub end: i64,

    pub candidate_count: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Candidate {
    pub poll: Pubkey,

    #[max_len(32)]
    pub name: String,

    pub votes: u64,
}

#[account]
#[derive(InitSpace)]
pub struct Voter {
    pub has_voted: bool,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid voting time range")]
    InvalidTimeRange,

    #[msg("Voting has not started")]
    VotingNotStarted,

    #[msg("Voting has ended")]
    VotingEnded,

    #[msg("Unauthorized")]
    Unauthorized,

    #[msg("Already voted")]
    AlreadyVoted,

    #[msg("Invalid candidate")]
    InvalidCandidate,

    #[msg("Overflow")]
    Overflow,

    #[msg("Name too long")]
    NameTooLong,

    #[msg("Description too long")]
    DescriptionTooLong,

    #[msg("Maximum number of candidates reached")]
    MaxCandidatesReached,

    #[msg("Voting has not ended yet")]
    VotingNotEnded,
}

fn normalize_name(name: &str) -> String {
    name.trim().to_lowercase()
}


/*  

use anchor_lang::prelude::*;

declare_id!("5R9uwG6KfeLAhNm64AXGxeCSBUnfBJ9eXWrLev8npBKh");

#[program]
pub mod voting {
    use super::*;

    pub fn init_poll(
        ctx: Context<InitPoll>,
        _poll_id: u64,
        start: u64,
        end: u64,
        name: String,
        description: String,
    ) -> Result<()> {
        let poll = &mut ctx.accounts.poll_account;

        poll.poll_description = description;
        poll.poll_name = name;
        poll.poll_voting_start = start;
        poll.poll_voting_end = end;

        Ok(())
    }

    pub fn init_candidate(
        ctx: Context<InitializeCandidate>,
        _poll_id: u64,
        candidate: String, // FIXED: was u64
    ) -> Result<()> {
        ctx.accounts.candidate_account.candidate_name = candidate;

        ctx.accounts.poll_account.poll_option_index += 1;

        Ok(())
    }

    pub fn vote(
        ctx: Context<Vote>,
        _poll_id: u64,
        _candidate: String, // kept but unused
    ) -> Result<()> {
        let candidate = &mut ctx.accounts.candidate_account;

        let current_time = Clock::get()?.unix_timestamp;

        if current_time > ctx.accounts.poll_account.poll_voting_end as i64 {
            return Err(ErrorCode::VotingEnded.into()); // FIXED
        }

        if current_time <= ctx.accounts.poll_account.poll_voting_start as i64 {
            return Err(ErrorCode::VotingNotStarted.into()); 
        }

        candidate.candidate_votes += 1;

        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(poll_id: u64)]
pub struct InitPoll<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        init,
        payer = signer,
        space = 8 + PollAccount::INIT_SPACE,
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()], 
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(poll_id: u64, candidates: String)]
pub struct InitializeCandidate<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()], 
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,

    #[account(
        init,
        payer = signer,
        space = 8 + CandidateAccount::INIT_SPACE,
        seeds = [
            poll_id.to_le_bytes().as_ref(),
            candidates.as_bytes() // FIXED
        ],
        bump
    )]
    pub candidate_account: Account<'info, CandidateAccount>,

    pub system_program: Program<'info, System>,
}


#[derive(Accounts)]
#[instruction(poll_id: u64, candidate: String)]
pub struct Vote<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"poll".as_ref(), poll_id.to_le_bytes().as_ref()], 
        bump
    )]
    pub poll_account: Account<'info, PollAccount>,

    #[account(
        mut,
        seeds = [
            poll_id.to_le_bytes().as_ref(),
            candidate.as_bytes() 
        ],
        bump
    )]
    pub candidate_account: Account<'info, CandidateAccount>,
}


#[account]
#[derive(InitSpace)]
pub struct PollAccount {
    #[max_len(32)]
    pub poll_name: String,

    #[max_len(280)]
    pub poll_description: String,

    pub poll_voting_start: u64,
    pub poll_voting_end: u64,
    pub poll_option_index: u64,
}


#[account]
#[derive(InitSpace)]
pub struct CandidateAccount {
    #[max_len(32)]
    pub candidate_name: String,
    pub candidate_votes: u64,
}


#[error_code]
pub enum ErrorCode {
    #[msg("Voting has not started yet")]
    VotingNotStarted,
    #[msg("Voting has ended")]
    VotingEnded,
}

*/
