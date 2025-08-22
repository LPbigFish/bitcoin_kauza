# Bitcoinová kauza

## Úvod

Bitcoinová kauza (někdy označovaná také jako bitcoinová aféra) je mediální označení případu týkajícího se daru v hodnotě přibližně jedné miliardy korun v bitcoinech. Tento dar v březnu 2025 přijalo ministerstvo spravedlnosti pod vedením ministra Pavla Blažka (ODS) od odsouzeného překupníka drog Tomáše Jiřikovského.[^1]

## Pátrání

Žádný z mediálních serverů neposkytl přímý odkaz na data z bitcoinového blockchainu. Z tohoto důvodu jsem se rozhodl hledat sám.

### Základní informace

`Blažek původně uvedl, že kryptopeněženka byla otevřena za účasti notáře, který se podle zápisu dostavil 7. března. Jak však zjistil Radiožurnál, z peněženky odešly dvěma účtům stovky bitcoinů v hodnotě asi dvou miliard korun už o den dříve.`[^2]

Tímto máme stanovené období mezi **6. a 7. březnem 2025**.  

`Finální částka pro výpočet je tak 1562 bitcoinů, z nichž stát dostal 468,468 bitcoinu.`[^2]

Známe tedy i množství, které bylo skutečně připsáno na adresu. Po převedení na satoshi (sats[^3]) dostáváme hodnotu **46 846 800 000 sats**.

### Data

Pro analýzu jsem využil veřejně dostupná data z [blockdata.loyce.club](http://blockdata.loyce.club/). Nejprve jsem formátoval transakce, ale zjistil jsem, že stažený dataset neobsahoval všechny výstupy. Proto jsem musel přidat i ty a pokračovat v pátrání. Hledám jen adresu, kde se připočítala suma, což mi hledáni dosti usnadňuje.

> The address of our Czech Ministry is: 
> `bc1qm8955nwl67lw96ew03g9a0f2adl5nt2uqp79my`

Bingo! Jedná se o standardní P2WPKH adresu. Ke dni 22. srpna 2025 na ní bylo **40.46800923 BTC**.[^4]  

![Vládní adresa](.github/gov_wallet.png)

Díky historii můžeme nahlédnout i do jedné z adres pana Jiřikovského:

![Nová adresa](.github/new_wallet.png)

Na tuto novou adresu[^5] přišlo celkem **546.34 BTC**, z nichž **228.000 BTC** bylo následně převedeno na ministerskou peněženku.[^4]

Z této adresy pak odešlo několik transakcí[^6]. Ty jsou naprosto běžné – peněženka (pravděpodobně Electron nebo podobná) využívala tzv. *change* adresy[^7], kam se připisovaly zbytky z transakcí.

Kvůli způsobu, jakým je Bitcoin navržen, není možné vystopovat všechny adresy[^8], ke kterým má Jiřikovský přístup. Jejich počet se pohybuje ve **stovkách až tisících**, protože jsou od sebe odvozeny pomocí hierarchické struktury HD peněženek[^9].

### Závěr

Na základě dostupných informací se podařilo dohledat jak adresu ministerstva[^4], tak i jednu z adres Tomáše Jiřikovského[^5]. Z blockchainové historie je patrné, že Jiřikovský s bitcoiny aktivně nakládal ještě předtím, než byl v noci ze 14. na 15. srpna 2025 znovu zadržen[^10].

## Zdroje
[^1]: [Wikipedie: Bitcoinová kauza](https://cs.wikipedia.org/wiki/Bitcoinov%C3%A1_kauza)  
[^2]: [Wikipedie: Bitcoinová kauza – Vydání bitcoinů](https://cs.wikipedia.org/wiki/Bitcoinov%C3%A1_kauza#Vyd%C3%A1n%C3%AD_bitcoin%C5%AF)  
[^3]: [Kraken.com: What are bitcoin satoshis?](https://www.kraken.com/learn/what-are-bitcoin-satoshis-sats)  
[^4]: [Blockchain.com: Adresa bc1qm-p79my (ministerstvo)](https://www.blockchain.com/explorer/addresses/btc/bc1qm8955nwl67lw96ew03g9a0f2adl5nt2uqp79my)  
[^5]: [Blockchain.com: Adresa bc1qm-5g94l (Tomáš Jiřikovský)](https://www.blockchain.com/explorer/addresses/BTC/bc1qm0mp629dp4n0rkcqpxh53scs8ds58ex3m5g94l)  
[^6]: [Learn Me A Bitcoin: Transactions](https://learnmeabitcoin.com/beginners/guide/transactions/)  
[^7]: [Learn Me A Bitcoin: Derivation Paths – Change](https://learnmeabitcoin.com/technical/keys/hd-wallets/derivation-paths/#change)  
[^8]: [Wikipedie: Bitcoinová kauza – Bitcoin, peněženka a adresa](https://cs.wikipedia.org/wiki/Bitcoinov%C3%A1_kauza#Bitcoin,_pen%C4%9B%C5%BEenka_a_adresa)  
[^9]: [Learn Me A Bitcoin: HD Wallets](https://learnmeabitcoin.com/technical/keys/hd-wallets/)  
[^10]: [Wikipedie: Bitcoinová kauza – Tomáš Jiřikovský](https://cs.wikipedia.org/wiki/Bitcoinov%C3%A1_kauza#Tom%C3%A1%C5%A1_Ji%C5%99ikovsk%C3%BD)  
