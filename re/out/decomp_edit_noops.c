=== FUN_1400df6c0 1400df6c0

undefined8 FUN_1400df6c0(longlong param_1,int param_2)

{
  longlong lVar1;
  
  if ((*(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf0) !=
       *(longlong *)(*(longlong *)(param_1 + 0xf8) + 0xf8)) && (param_2 == 0xe120)) {
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(int *)(lVar1 + 0x10) < 1) {
      if (*(longlong *)(lVar1 + 0x28) != *(longlong *)(lVar1 + 0x30)) {
        FUN_140020260();
        *(undefined8 *)(lVar1 + 0x30) = *(undefined8 *)(lVar1 + 0x28);
      }
    }
    *(int *)(lVar1 + 0x10) = *(int *)(lVar1 + 0x10) + 1;
    FUN_1400c5f30(*(undefined8 *)(param_1 + 0xe8),*(longlong *)(param_1 + 0xf8) + 0xf0);
    lVar1 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar1 + 0xf0) != *(longlong *)(lVar1 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar1 + 0xf8) = *(undefined8 *)(lVar1 + 0xf0);
    }
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 400);
    if (*(longlong *)(lVar1 + 0x30) - *(longlong *)(lVar1 + 0x28) >> 4 != 0) {
      FUN_1401643b8(*(longlong *)(param_1 + 0xe8),0,0x7001,0);
    }
    FUN_1400cfeb0(*(undefined8 *)(param_1 + 0xe8));
  }
  return 1;
}


=== FUN_1400df380 1400df380

undefined8 FUN_1400df380(longlong param_1,int param_2)

{
  int *piVar1;
  longlong lVar2;
  longlong *plVar3;
  longlong lVar4;
  char cVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong lVar10;
  longlong *plVar11;
  
  if (param_2 == 0xe12a) {
    lVar10 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar10 + 0xf0) != *(longlong *)(lVar10 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar10 + 0xf8) = *(undefined8 *)(lVar10 + 0xf0);
      lVar10 = *(longlong *)(param_1 + 0xf8);
    }
    lVar7 = 0;
    lVar2 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
    plVar6 = *(longlong **)(lVar2 + 0x330);
    plVar11 = *(longlong **)(lVar2 + 0x328);
    if (plVar11 != plVar6) {
      do {
        cVar5 = FUN_14000e560(plVar11,&DAT_1404067a8);
        if (cVar5 != '\0') {
          lVar10 = *(longlong *)(param_1 + 0xf8);
          plVar3 = *(longlong **)(lVar10 + 0xf8);
          if (plVar3 == *(longlong **)(lVar10 + 0x100)) {
            FUN_1400209b0(lVar10 + 0xf0,plVar3,plVar11);
          }
          else {
            *plVar3 = 0;
            plVar3[1] = 0;
            if (plVar11[1] != 0) {
              LOCK();
              piVar1 = (int *)(plVar11[1] + 8);
              *piVar1 = *piVar1 + 1;
              UNLOCK();
            }
            *plVar3 = *plVar11;
            plVar3[1] = plVar11[1];
            *(longlong *)(lVar10 + 0xf8) = *(longlong *)(lVar10 + 0xf8) + 0x10;
          }
          plVar3 = *(longlong **)(*plVar11 + 0x60);
          for (plVar9 = *(longlong **)(*plVar11 + 0x58); plVar9 != plVar3; plVar9 = plVar9 + 2) {
            FUN_1400df670(plVar9,param_1);
            plVar8 = (longlong *)(*plVar9 + 0x58);
            if (*plVar8 != *(longlong *)(*plVar9 + 0x60)) {
              FUN_14004af90(plVar8,FUN_1400df670,param_1);
            }
          }
        }
        plVar11 = plVar11 + 2;
      } while (plVar11 != plVar6);
      lVar10 = *(longlong *)(param_1 + 0xf8);
    }
    if (DAT_1404067b5 != '\0') {
      lVar2 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar4 = *(longlong *)(lVar2 + 0x358);
      FUN_1400adff0(lVar10 + 0xf0,*(undefined8 *)(lVar10 + 0xf8),lVar4,
                    *(longlong *)(lVar2 + 0x360) - lVar4 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x340);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x348) - lVar2 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x388);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x390) - lVar2 >> 4);
      lVar10 = *(longlong *)(*(longlong *)(param_1 + 0xe8) + 0x180);
      lVar2 = *(longlong *)(lVar10 + 0x370);
      FUN_1400adff0(*(longlong *)(param_1 + 0xf8) + 0xf0,
                    *(undefined8 *)(*(longlong *)(param_1 + 0xf8) + 0xf8),lVar2,
                    *(longlong *)(lVar10 + 0x378) - lVar2 >> 4);
    }
    *(undefined1 *)(*(longlong *)(param_1 + 0xf8) + 0x11c) = 0;
    FUN_1400f576c(param_1);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) goto LAB_1400df64e;
  }
  else {
    if (param_2 != 0x803b) {
      return 1;
    }
    lVar7 = *(longlong *)(param_1 + 0xf8);
    if (*(longlong *)(lVar7 + 0xf0) != *(longlong *)(lVar7 + 0xf8)) {
      FUN_140020260();
      *(undefined8 *)(lVar7 + 0xf8) = *(undefined8 *)(lVar7 + 0xf0);
    }
    FUN_1400f576c(param_1);
    plVar6 = (longlong *)FUN_14010423c();
    if (plVar6 == (longlong *)0x0) {
      lVar7 = 0;
      goto LAB_1400df64e;
    }
  }
  lVar7 = (**(code **)(*plVar6 + 0xe8))(plVar6);
LAB_1400df64e:
  (**(code **)(*(longlong *)(lVar7 + 0x7d20) + 0x748))();
  return 1;
}


