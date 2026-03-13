import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
// Client
console.log("My address:", wallet.keypair.publicKey.toString());
const balance = await connection.getBalance(wallet.keypair.publicKey);
console.log(`My balance: ${balance / web3.LAMPORTS_PER_SOL} SOL`);
import * as anchor from "@coral-xyz/anchor";
// Manually initialize variables that are automatically defined in Playground
const PROGRAM_ID = new web3.PublicKey(/* Program id */);
const connection = new web3.Connection("https://api.devnet.solana.com", "confirmed");
const wallet = { keypair: web3.Keypair.generate() };


describe("perrerachain", () => {

const provider = anchor.AnchorProvider.env();
anchor.setProvider(provider);

const program = anchor.workspace.Perrerachain;

const perro = anchor.web3.Keypair.generate();

it("Registrar perro", async () => {

await program.methods
.crearPerro("Firulais", 3, "Labrador")
.accounts({
perro: perro.publicKey,
usuario: provider.wallet.publicKey,
systemProgram: anchor.web3.SystemProgram.programId
})
.signers([perro])
.rpc();

console.log("Perro registrado");

});

it("Leer perro", async () => {

const datos = await program.account.perro.fetch(perro.publicKey);

console.log("Nombre:", datos.nombre);
console.log("Edad:", datos.edad);
console.log("Raza:", datos.raza);

});

it("Actualizar perro", async () => {

await program.methods
.actualizarPerro("Firulais", 4, "Labrador")
.accounts({
perro: perro.publicKey
})
.rpc();

console.log("Perro actualizado");

});

it("Eliminar perro", async () => {

await program.methods
.eliminarPerro()
.accounts({
perro: perro.publicKey,
usuario: provider.wallet.publicKey
})
.rpc();

console.log("Perro eliminado");

});

});