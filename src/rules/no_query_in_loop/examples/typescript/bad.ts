// Code that D1 no-query-in-loop must flag. Each flagged line ends with the expect marker. This
// file is test data: it is not compiled.

import { Injectable } from "@nestjs/common";
import { InjectRepository } from "@nestjs/typeorm";
import { Repository } from "typeorm";

@Injectable()
export class OrderService {
  private orders: OrderRepository;
  readonly customers: CustomerRepo;
  lines: LineDao;
  #invoices: InvoiceRepository;

  constructor(
    @InjectRepository(Shipment) private readonly shipments: Repository<Shipment>,
    protected refunds: RefundRepository,
    public notes: NoteRepository,
    readonly tags: TagRepository,
    private optional?: OptionRepository,
  ) {}

  async forBody(ids: number[]) {
    for (let i = 0; i < ids.length; i++) {
      await this.orders.findOne(ids[i]); // proctor: expect
    }
  }

  async forOfBody(ids: number[]) {
    for (const id of ids) {
      await this.customers.findOneBy({ id }); // proctor: expect
    }
  }

  async forInBody(byId: Record<string, number>) {
    for (const key in byId) {
      await this.lines.findByOrder(byId[key]); // proctor: expect
    }
  }

  async whileBody(queue: number[]) {
    while (queue.length > 0) {
      await this.#invoices.findOne(queue.pop()); // proctor: expect
    }
  }

  async doBody(queue: number[]) {
    do {
      await this.shipments.findOneBy({ id: queue.pop() }); // proctor: expect
    } while (queue.length > 0);
  }

  async bodyWithNoBraces(ids: number[]) {
    for (const id of ids) await this.refunds.findOne(id); // proctor: expect
  }

  async eachParameterProperty(ids: number[]) {
    for (const id of ids) {
      await this.notes.findBy({ id }); // proctor: expect
      await this.tags.countBy({ id }); // proctor: expect
      await this.optional?.findOne(id); // proctor: expect
    }
  }

  async eachReadWord(ids: number[]) {
    for (const id of ids) {
      await this.orders.find({ where: { id } }); // proctor: expect
      await this.orders.fetchLines(id); // proctor: expect
      await this.orders.loadOne(id); // proctor: expect
      await this.orders.readTotals(id); // proctor: expect
      await this.orders.queryByStatus(id); // proctor: expect
      await this.orders.searchByText(id); // proctor: expect
      await this.orders.listForCustomer(id); // proctor: expect
      await this.orders.streamAll(id); // proctor: expect
      await this.orders.count({ where: { id } }); // proctor: expect
      await this.orders.exists({ where: { id } }); // proctor: expect
      await this.orders.getById(id); // proctor: expect
      await this.orders.getAll(id); // proctor: expect
      await this.orders.FindOne(id); // proctor: expect
    }
  }

  forEachArrow(ids: number[]) {
    ids.forEach((id) => this.orders.findOne(id)); // proctor: expect
  }

  forEachArrowWithABlock(ids: number[]) {
    ids.forEach((id) => {
      this.orders.findOne(id); // proctor: expect
    });
  }

  async mapArrow(ids: number[]) {
    return Promise.all(ids.map(async (id) => this.orders.findOne(id))); // proctor: expect
  }

  async flatMapFunction(ids: number[]) {
    return ids.flatMap(function (id) {
      return this.orders.findBy({ id }); // proctor: expect
    });
  }

  async lambdaInsideALoop(ids: number[]) {
    for (const id of ids) {
      await this.orders.findOne(id).then((order) => this.lines.findByOrder(order)); // proctor: expect
    }
  }

  async chainOverManyLines(ids: number[]) {
    for (const id of ids) {
      await this.orders
        .findOneBy({ id }) // proctor: expect
        .then((order) => order);
    }
  }

  async nestedLoops(groups: number[][]) {
    for (const group of groups) {
      for (const id of group) {
        await this.orders.findOne(id); // proctor: expect
      }
    }
  }

  async headerOfAnInnerLoop(customerIds: number[]) {
    for (const customer of customerIds) {
      for (const order of await this.orders.findBy({ customer })) { // proctor: expect
        handle(order);
      }
    }
  }

  async nameWithNoThis(ids: number[]) {
    for (const id of ids) {
      await orders.findOne(id); // proctor: expect
    }
  }
}
