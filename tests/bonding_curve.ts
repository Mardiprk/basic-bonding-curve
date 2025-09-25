import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { BondingCurve } from "../target/types/bonding_curve";
import { PublicKey, SystemProgram } from "@solana/web3.js";
import { getAssociatedTokenAddressSync, createMint, createAccount, mintTo } from "@solana/spl-token";

describe("bonding_curve", () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.BondingCurve as Program<BondingCurve>;

  const authority = provider.wallet as anchor.Wallet;
  let bondingCurvePda: PublicKey;
  let bump: number;

  let tokenMint: PublicKey;
  let reverseMint: PublicKey;

  let userTokenAccount: PublicKey;
  let userReverseAccount: PublicKey;
  let curveReserveAccount: PublicKey;

  before(async () => {
    // Create two mints: tokenMint (our curve token) and reverseMint (collateral like USDC)
    tokenMint = await createMint(
      provider.connection,
      authority.payer,
      authority.publicKey,
      null,
      6 // decimals
    );

    reverseMint = await createMint(
      provider.connection,
      authority.payer,
      authority.publicKey,
      null,
      6
    );

    // Create user ATA for both
    userTokenAccount = await createAccount(
      provider.connection,
      authority.payer,
      tokenMint,
      authority.publicKey
    );

    userReverseAccount = await createAccount(
      provider.connection,
      authority.payer,
      reverseMint,
      authority.publicKey
    );

    // Mint some reverse tokens to user (simulate USDC to spend)
    await mintTo(
      provider.connection,
      authority.payer,
      reverseMint,
      userReverseAccount,
      authority.publicKey,
      1_000_000_000 // 1000 reverse tokens
    );

    // PDA for bonding curve state
    [bondingCurvePda, bump] = PublicKey.findProgramAddressSync(
      [Buffer.from("bc"), authority.publicKey.toBuffer()],
      program.programId
    );

    // Reserve token account owned by PDA
    curveReserveAccount = await createAccount(
      provider.connection,
      authority.payer,
      reverseMint,
      bondingCurvePda // PDA owns reserve
    );
  });

  it("Initialize bonding curve", async () => {
    await program.methods
      .initialize(new anchor.BN(0), new anchor.BN(500)) // initial supply, ratio
      .accounts({
        authority: authority.publicKey,
        bondingCurve: bondingCurvePda,
        tokenMint,
        reverseMint,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    const curveAccount = await program.account.bondingCurve.fetch(bondingCurvePda);
    console.log("Curve state after init:", curveAccount);
  });

  it("Buy tokens", async () => {
    await program.methods
      .buyTokens(new anchor.BN(100_000)) // spend 0.1 reverse
      .accounts({
        user: authority.publicKey,
        bondingCurve: bondingCurvePda,
        tokenMint,
        userTokenAccount,
        userReverseAccount,
        curveReserveAccount,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .rpc();

    const userTokenAcc = await provider.connection.getTokenAccountBalance(userTokenAccount);
    const userReverseAcc = await provider.connection.getTokenAccountBalance(userReverseAccount);
    console.log("User tokens after buy:", userTokenAcc.value.amount);
    console.log("User reverse after buy:", userReverseAcc.value.amount);
  });

  it("Sell tokens", async () => {
    await program.methods
      .sellTokens(new anchor.BN(10)) // sell 10 curve tokens back
      .accounts({
        user: authority.publicKey,
        bondingCurve: bondingCurvePda,
        tokenMint,
        userTokenAccount,
        userReverseAccount,
        curveReserveAccount,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .rpc();

    const userTokenAcc = await provider.connection.getTokenAccountBalance(userTokenAccount);
    const userReverseAcc = await provider.connection.getTokenAccountBalance(userReverseAccount);
    console.log("User tokens after sell:", userTokenAcc.value.amount);
    console.log("User reverse after sell:", userReverseAcc.value.amount);
  });
});
