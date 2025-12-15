export class GamesPageRequest {
    pageSize: number;
    pageIndex: number;

    constructor(pageSize: number, pageIndex: number) {
        this.pageSize = pageSize;
        this.pageIndex = pageIndex;
    }
}

export interface GamesPageResponse {
    pageCount: number;
    items: GamesDataRow[];
}

export interface GamesDataRow {
    name: string;
    store: string;
    developer: DeveloperRef;
    publisher: PublisherRef;
    price: Price | undefined;
    usualPrice: Price | undefined;
    lastStoreCheckDate: Date;
    purchaseDate: Date | undefined;
    lastPlayedDate: Date | undefined;
    inStoreRating: Rating | undefined;
}

export class Price {
    private readonly _rawValue: number;
    private readonly _magnitude: number;
    private readonly _currency: string;
    
    constructor(data: {
        rawValue: number,
        magnitude: number,
        currency: string
    }) {
        this._rawValue = data.rawValue;
        this._magnitude = data.magnitude;
        this._currency = data.currency;
    }
    
    get value(): number {
        return this._rawValue * Math.pow(10, this._magnitude);
    }
    
    get currency(): string {
        return this._currency;
    }
}

export class DeveloperRef {
    private readonly _name: string;

    constructor(data: { name: string }) {
        this._name = data.name;
    }
    
    get name(): string {
        return this._name;
    }
}

export class PublisherRef {
    private readonly _name: string;

    constructor(data: { name: string }) {
        this._name = data.name;
    }

    get name(): string {
        return this._name;
    }
}

export class Rating {
    private readonly _rawValue: number;
    private readonly _maxValue: number;
    
    constructor(data: {
        rawValue: number,
        maxValue: number
    }) {
        this._rawValue = data.rawValue;
        this._maxValue = data.maxValue;
    }
    
    get value(): number {
        return this._rawValue / this._maxValue;
    }
}